#!/usr/bin/env python3
"""Reconcile the two Montcornet validation groups with their 28 full replays."""
import argparse
import csv
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import runpy
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TOOLS = ROOT / "tools"
sys.path.insert(0, str(TOOLS))
from panel_evidence import document, read_experiments  # noqa: E402
from panel_audit import require  # noqa: E402

SEEDS = range(1, 29)
SCENARIO = "montcornet"
PACK = "1940-france"
LIMIT = 2400


def groups(logs=HERE):
    parse = runpy.run_path(str(TOOLS / "panel"))["parse_validate"]
    cases = []
    for name in ("seeds-1-4.txt", "seeds-5-28.txt"):
        case, = read_experiments((logs / name).read_text(encoding="utf-8"), parse, name)
        exp = case["experiment"]
        require(case["scenario"] == SCENARIO and exp["pack"] == PACK and
                exp["reference_limit_s"] == exp["options"]["time_limit_s"] == LIMIT,
                f"{name}: unexpected experiment")
        require([b["evidence"]["metric"] for b in case["bands"]] ==
                ["event_share", "event_share", "attacker_vehicles_lost", "attacker_incapacitated", "event_value"],
                f"{name}: unexpected measurements")
        cases.append(case)
    require([[int(s["seed"]) for s in c["experiment"]["seeds"]] for c in cases] ==
            [list(range(1, 5)), list(range(5, 29))], "unexpected seed groups")
    a, b = (c["experiment"] for c in cases)
    def setup(e):
        return e["pack_hash"], e["build"], {k:v for k,v in e["options"].items() if k not in ("seed0", "runs")}
    require(setup(a) == setup(b), "different builds, packs or simulation options in the two groups")
    return cases


def capture(rb, folder, jobs):
    """Cache by binary and validate each stored file before reuse."""
    gallery = runpy.run_path(str(TOOLS / "starter-gallery"))
    binary = hashlib.sha256(rb.read_bytes()).hexdigest()
    folder.mkdir(parents=True, exist_ok=True)

    def record(seed):
        stem = f"{SCENARIO}-s{seed}"
        path, index = folder / f"{stem}.json", folder / f"{stem}.entry"
        if path.exists() or index.exists():
            require(path.is_file() and index.is_file(),
                    f"incomplete recording at {path}, use a separate cache folder")
            old = json.loads(index.read_bytes())
            require(old.get("entry", {}).get("file") == path.name and
                    old.get("sha256") == hashlib.sha256(path.read_bytes()).hexdigest(),
                    f"refusing to replace unverified recording at {path}")
            if old["binary"] == binary:
                return
        with tempfile.TemporaryDirectory(dir=folder) as tmp:
            entry, data = gallery["record"](rb, Path(tmp), PACK, stem, LIMIT)
            require(entry["seed"] == seed and entry["bytes"] == len(data), f"incorrect recording for seed {seed}")
            entry["file"] = path.name
            meta = dict(binary=binary, sha256=hashlib.sha256(data).hexdigest(), entry=entry)
            draft = Path(tmp) / index.name
            draft.write_text(json.dumps(meta, ensure_ascii=False) + "\n", encoding="utf-8")
            (Path(tmp) / path.name).replace(path)
            draft.replace(index)
        print(f"Recorded seed {seed}", flush=True)

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        list(pool.map(record, SEEDS))


def load(folder, seed):
    stem = f"{SCENARIO}-s{seed}"
    meta = json.loads((folder / f"{stem}.entry").read_bytes())
    raw = (folder / f"{stem}.json").read_bytes()
    entry = meta["entry"]
    require(entry["file"] == f"{stem}.json" and "parts" not in entry and "sim" not in entry
            and meta["sha256"] == hashlib.sha256(raw).hexdigest() and entry["bytes"] == len(raw),
            f"seed {seed}: recording or index changed")
    data = json.loads(raw)
    fields = ("build", "scenario", "seed", "options")
    require(all(entry[k] == data["meta"][k] for k in fields)
            and entry["duration_s"] == data["duration"] and entry["outcome"] == data["outcome"]
            and entry["pack"] == dict(id=data["meta"]["pack"], hash=data["meta"]["pack_hash"]),
            f"seed {seed}: index and recording disagree")
    return meta["binary"], entry, data


def capture_args():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--recordings", required=True, type=Path, help="folder for replays and their indexes")
    parser.add_argument("--rb", type=Path, help="record missing seeds with this binary or reuse its verified cache")
    parser.add_argument("--jobs", default=1, type=int, help="number of simultaneous single-thread recordings")
    parser.add_argument("--logs", default=HERE, type=Path, help="folder with seeds-1-4.txt and seeds-5-28.txt")
    parser.add_argument("--out", type=Path, help="folder for the offline review and its evidence tables")
    args = parser.parse_args()
    if args.jobs < 1 or not (args.out or args.rb):
        parser.error("choose --rb or --out or both, with at least one job")
    return args


def main():
    args = capture_args()
    folder = args.recordings.resolve()
    if args.rb:
        capture(args.rb.resolve(), folder, args.jobs)
    if args.out:
        recorded, events = export(groups(args.logs), folder, args.out.resolve())
        print(f"{recorded} recordings verified · {events} perforations and knockouts · {args.out.resolve()}")


def hit_records(vehicle, logged):
    """Check each replay hit against the ordered event log, including ties."""
    detail = [(h[0],h[1],h[9],h[10]) for h in vehicle["hits"]]
    later = [(h[0],h[1],h[3],h[4]) for h in vehicle.get("later_hits", [])]
    recorded = detail + later
    if len(detail) == 200 and "later_hits" not in vehicle:
        # Archived recordings stop at 200 details. Only use their extra
        # logged events after checking the identity and order of the prefix.
        require(logged[:200] == detail, f"impact prefix differs for {vehicle['name']}")
    else:
        require(logged == recorded, f"impact sequence differs for {vehicle['name']}")
    return logged, len(logged)-len(detail)


def inspect(case, i, data):
    """Recompute loss times and perforation counts independently of the pool.

    The shooter and target slots in the nested hit records are stable across
    events. The older state-change event has only a display name, so require
    a one-to-one map of names to platforms before resolving a knockout.
    """
    exp, bands = case["experiment"], case["bands"]
    row = exp["seeds"][i]
    seed = int(row["seed"])
    meta, stop = data["meta"], data["stop"]
    require(meta["build"] == exp["build"] and meta["pack"] == exp["pack"]
            and meta["pack_hash"] == exp["pack_hash"]
            and meta["scenario"] == SCENARIO and meta["seed"] == seed
            and data["duration"] == row["duration_s"] == LIMIT
            and stop["at_limit"] and stop["deadline_rule"] and not stop["run_on_cut"]
            and data["outcome"] == row["outcome"] == "TimeLimit", f"seed {seed}: different trial")
    # Gallery frames can be thinned. They do not decide a loss or a hit.
    def simulation(options):
        return {k:v for k,v in options.items() if k not in ("seed", "seed0", "runs", "hz", "thin_s", "no_legacy")}
    require(meta["options"]["seed"] == seed and simulation(meta["options"]) == simulation(exp["options"]),
            f"seed {seed}: different run options")
    vehicles = data["platforms"]
    ids = {v["name"]:k for k,v in enumerate(vehicles)}
    tanks = {k:v for k,v in enumerate(vehicles) if v["side"] == meta["attacker"] and v["type"] == "Renault R35"}
    require(len(ids) == len(vehicles) and len(tanks) == 30, f"seed {seed}: inconsistent roster")
    knocked = {}
    through_at_loss = {}
    logged = {k:[] for k in tanks}
    for t, kind, shooter, _, text in data["events2"]:
        if kind == "vehicle" and " hit by " in text:
            k = ids[text.split(" hit by ", 1)[0]]
            if k in tanks:
                match = re.search(r" at (\d+) m: \d+ mm vs \d+ mm(, perforated)?$", text)
                require(match, f"seed {seed}: unrecognised strike")
                logged[k].append((t, shooter, bool(match[2]), int(match[1])))
        if kind == "vehicle" and text.endswith(": knocked out"):
            k = ids[text.removesuffix(": knocked out")]
            if k in tanks:
                require(k not in knocked, f"seed {seed}: duplicate knockout")
                knocked[k] = t
                through_at_loss[k] = sum(h[2] for h in logged[k])
    require(set(knocked) == {k for k,v in tanks.items() if v["state"] != "running"},
            f"seed {seed}: knockout events differ from final vehicle states")
    losses, ranges = [bands[j]["evidence"]["seeds"][i] for j in (2,4)]
    require(len(knocked) == losses["value"], f"seed {seed}: loss total differs from C3")
    events, hit_tanks, hits, overflow = [], set(), 0, 0
    for k, v in tanks.items():
        strikes, extra = hit_records(v, logged[k])
        hits += len(strikes)
        overflow += extra
        for t, by, through, distance in strikes:
            if not through:
                continue
            require(0 <= by < len(data["persons"]) and data["persons"][by]["side"] != meta["attacker"],
                    f"seed {seed}: unexpected perforation by person {by}")
            hit_tanks.add(k)
            events.append(dict(seed=seed, time_s=t, slot=k, vehicle=v["name"], event="perforation",
                               shooter=by, range_m=distance))
    # All R35 perforations in this trial are from opposing guns. The replay
    # rounds ranges to metres. Check its order statistic to half a metre.
    distances = sorted(e["range_m"] for e in events)
    require(len(distances) == ranges["observations"] and
            (abs(distances[len(distances)//2]-ranges["value"]) <= .501 if distances else ranges["value"] is None),
            f"seed {seed}: count or median differs from C5")
    # New recordings preserve the initial ruling, before later exits,
    # wounds or fires change the sampled state. Older recordings carry
    # only the loss event. Leave their seat and rule fields empty.
    snapshots = {k:v["loss"] for k,v in tanks.items() if "loss" in v}
    require(not snapshots or set(snapshots) == set(knocked), f"seed {seed}: partial knockout records")
    for k, t in knocked.items():
        row = dict(seed=seed, time_s=t, slot=k, vehicle=tanks[k]["name"], event="knockout",
                   shooter="", range_m="", perforations_at_loss=through_at_loss[k],
                   rule="", commander="", driver="")
        if k in snapshots:
            loss = snapshots[k]
            require(loss["t"] == t and loss["perforations"] == through_at_loss[k] and len(loss["crew"]) == 2,
                    f"seed {seed}: knockout record differs for {row['vehicle']}")
            row["rule"] = loss["rule"]
            for (role, _), seat in zip(tanks[k]["crew"], loss["crew"], strict=True):
                require(role in ("commander", "driver"), f"seed {seed}: unknown seat")
                row[role] = f"{seat[0]} {seat[1]}" if seat else "empty"
                if loss["rule"] == "no_able_crew":
                    require(not seat or seat[1] != "able", f"seed {seed}: recorded able crew at knockout")
        events.append(row)
    events.sort(key=lambda e:e["time_s"])
    summary = dict(seed=seed, hits=hits, beyond_detail=overflow, perforations=len(distances),
                   tanks_perforated=len(hit_tanks), tanks_lost=len(knocked),
                   lost_without_perforation=sum(n == 0 for n in through_at_loss.values()),
                   perforated_without_loss=len(hit_tanks-set(knocked)),
                   perforations_after_loss=sum(sum(h[2] for h in logged[k])-n for k,n in through_at_loss.items()),
                   first_loss_s=min(knocked.values(), default=""), last_loss_s=max(knocked.values(), default=""))
    return summary, events, ids["2e Cie 9"]


def moment_note(e, losses):
    """An observed interval is useful even when no single shot explains the knockout."""
    if e["event"] == "perforation":
        text = f"Shooter #{e['shooter']} at {e['range_m']} m."
        if e["slot"] not in losses:
            return text + " No knockout recorded."
        gap = round(losses[e["slot"]] - e["time_s"], 1)
        if gap == 0:
            return text + " The knockout was recorded at the same time."
        relation = "before" if gap > 0 else "after"
        return text + f" This hit came {abs(gap):.1f} s {relation} the knockout."
    if not e["rule"]:
        return "The original recording has no crew snapshot at the time of loss."
    rule = {"no_able_crew":"No able crew aboard", "burning":"Fire aboard",
            "destroyed":"Vehicle destroyed", "immobile_and_disarmed":"Unable to move or fire",
            "gun_disabled":"Gun disabled"}.get(e["rule"], e["rule"].replace("_", " "))
    def seat(role):
        name = role.capitalize()
        return (name+" seat empty" if e[role] == "empty"
                else name+" #"+e[role].replace("_", " "))
    return f"{rule} · {seat('commander')} · {seat('driver')} · Perforations at loss {e['perforations_at_loss']}"


def replay_controls(summary, events, comparison_slot, build):
    moments = []
    losses = {e["slot"]:e["time_s"] for e in events if e["event"] == "knockout"}
    for e in events:
        t = e["time_s"]
        timestamp = f"{int(t//60)}:{t%60:04.1f}"
        title = f"{e['vehicle']} · {e['event']}"
        moments.append(dict(label=f"{timestamp} · {title}", title=title,
                            note=moment_note(e, losses), time=t, start=max(0,round(t-4,1)), slot=e["slot"]))
    if not moments:
        moments.append(dict(label="6:35 · 2e Cie 9 · Lislet approach", title="Lislet approach",
                            note="No perforation or knockout in this run. Follow 2e Cie 9 on the road toward Lislet.",
                            time=395, start=391, slot=comparison_slot))
    first = next((i for i,e in enumerate(events) if e["event"] == "knockout"), 0)
    count = summary["perforations"]
    description = (f"R35s lost {summary['tanks_lost']} · Perforating rounds {count} · "
                   f"R35s perforated {summary['tanks_perforated']}")
    return dict(build=build, moments=moments, opening=first, description=description)


def guided_entry(entry, controls):
    """Use the same moments in the report, library and in-player chapter menu."""
    def cue(m):
        return dict(label=m["title"], time_s=m["time"], zoom=15, speed=1,
                    veh=m["slot"], followVeh=m["slot"], paused=True)
    points = [cue(m) for m in controls["moments"]]
    opening = points.pop(controls["opening"])
    return dict(entry, look_for=controls["description"], opening=dict(opening, chapters=points))


def write_csv(path, rows):
    with path.open("w", newline="", encoding="utf-8") as f:
        columns = list(dict.fromkeys(k for row in rows for k in row))
        writer = csv.DictWriter(f, fieldnames=columns, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def export(cases, folder, dest):
    """Write two movable sibling HTML files and the corresponding audit tables."""
    entries, summaries, events = [], [], []
    binaries = set()
    for group in cases:
        group["replays"] = {}
        for i,row in enumerate(group["experiment"]["seeds"]):
            binary, entry, data = load(folder, int(row["seed"]))
            binaries.add(binary)
            summary, history, slot = inspect(group, i, data)
            controls = replay_controls(summary, history, slot, entry["build"])
            group["replays"][row["seed"]] = controls
            entries.append(guided_entry(entry, controls))
            summaries.append(summary)
            events.extend(history)
            del data
    require(len(binaries) == 1 and len({e["build"] for e in entries}) == 1, "mixed recording builds")
    manifest = dict(format="rb-gallery", version=1, entries=entries, featured=entries[0]["file"])
    viewer = runpy.run_path(str(TOOLS / "viewer-offline"))["export"](manifest, *entries, source_dir=folder)
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "replays.html").write_text(viewer, encoding="utf-8")
    (dest / "index.html").write_text(document(cases), encoding="utf-8")
    write_csv(dest / "summary.csv", summaries)
    write_csv(dest / "events.csv", events)
    return len(entries), len(events)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError) as e:
        sys.exit(f"Montcornet study: {e}")
