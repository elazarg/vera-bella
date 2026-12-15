"""Run the predeclared field study, check every ledger and build a portable replay."""
import argparse
import base64
import csv
import gzip
import json
from math import dist
from pathlib import Path
from statistics import mean
import subprocess

from audit import audit, CLOSE, RELIEF

HERE = Path(__file__).resolve().parent
EXERCISES = ("reserve", "loan", "direct", "relay", "no-dispatch")
STAGES = ("field", "collection", "at_station", "intake", "ready", "transport",
          "at_clearing", "clearing", "complete")


def keys():
    for case in EXERCISES:
        for seed in range(1, 2 if case == "no-dispatch" else 4):
            for mode in ("entity", "timetable"):
                yield case, seed, mode


def generate(rb, out):
    out.mkdir(parents=True, exist_ok=True)
    for case, seed, mode in keys():
        name = f"{case}-{seed}-{mode}"
        cmd = [str(rb.resolve()), "battalion", "--field", case, "--seed", str(seed)]
        if mode == "timetable":
            cmd.append("--timetable")
        print(name, flush=True)
        data = subprocess.check_output(cmd)
        (out / (name + ".json")).write_bytes(data)
        if name == "relay-1-entity":
            repeat = subprocess.check_output(cmd)
            (out / "repeat.json").write_bytes(repeat)
            if data != repeat:
                raise ValueError("Entity repeat changed")


def per_origin(p, work, origin):
    people = [(case["times"], w) for case, w in zip(p["cases"], work)
              if origin is None or case["company"] == origin]
    duties = p["duties"]
    crews = p["crews"]
    origins = {o["company"] for o in p["cases"]} if origin is None else {origin}
    trips = [d for d in duties if crews[d["crew"]]["role"] == "Ambulance"
             and d["cases"] and d["office"] in origins]
    # Enabled crew seconds at the office, excluding the loan transfer legs.
    available = 5 * CLOSE * len(origins)
    if "loan" in p:
        out, back = [d for d in duties if d["transferTo"] is not None]
        if 0 in origins:
            available += back["start"] - out["end"]
        if 2 in origins:
            available -= back["end"] - out["start"]
    available -= sum((d["end"] or CLOSE) - d["start"] for d in trips)
    assert available >= 0
    returns = [d["end"] - d["start"] for d in trips if d["end"]]
    stages = {label: sum(len(ts) == k for ts, _ in people)
              for k, label in enumerate(STAGES, 1)}
    ready = sum((ts[5] if len(ts) > 5 else CLOSE) - ts[4] for ts, _ in people if len(ts) >= 5)
    relay_wait = at_relay = onward = 0
    gaps = []
    if p["field"]["case"] in ("relay", "no-dispatch"):
        for ts, w in people:
            arrival = w.get("Ambulance", {}).get("turn")
            if arrival is None:
                continue
            relay_wait += w.get("Shuttle", {}).get("start", CLOSE) - arrival
            if "Shuttle" not in w:
                at_relay += 1
                continue
            gaps.append(dist(w["Ambulance_bay"]["points"][-1], w["Shuttle_bay"]["points"][0]))
            onward += int(len(ts) == 6)
    time_to_rear = sum((ts[6] if len(ts) > 6 else CLOSE) - ts[0] for ts, _ in people)
    return dict(origin="all" if origin is None else "ABC"[origin], opened=len(people),
                **stages, first_leg=stages["transport"] - at_relay - onward,
                at_relay=at_relay, onward=onward, ride_wait_s=ready, relay_wait_s=relay_wait,
                to_rear_s=time_to_rear, trips=len(trips), returned=len(returns),
                mean_round_s=round(mean(returns), 2) if returns else "",
                free_s=available, bay_gap_max_m=round(max(gaps), 2) if gaps else "")


def station_radius(p):
    """Farthest actual or assigned bay from the station that books its work."""
    f = p["field"]
    centres = [f["places"][i]["start"] for i in f["watches"][0]]
    centres.append([790, 920])
    radius = 0
    for c, place in zip(p["crews"], f["places"]):
        if c["role"] != "Aid":
            office = 5 if c["role"] == "Shuttle" else c["home"]
            radius = max(radius, dist(place["start"], centres[office]))
    for leg in f["legs"]:
        d = p["duties"][leg["duty"]]
        role = p["crews"][d["crew"]]["role"]
        if role not in ("Truck", "Ambulance", "Shuttle") or leg["stop"] is None:
            continue
        if d["transferTo"] is not None:
            if leg["to"][1] == 585:  # crossing waypoint
                continue
            office = d["transferTo"]
        elif leg["start"] != d["start"]:
            office = 5 if role == "Shuttle" else d["office"]
        elif role == "Truck":
            office = p["reports"][d["paper"]]["company"]
        else:
            office = 5 if leg["to"][1] == 920 else 3
        radius = max(radius, dist(leg["points"][-1], centres[office]))
    return round(radius, 2)


def summarize(p, layout):
    work, concurrent = audit(p, layout)
    f = p["field"]
    deliveries = [d for d in p["duties"] if d["paper"] is not None and d["turn"]]
    inherited = [d for d in deliveries if p["reports"][d["paper"]]["at"] < RELIEF <= d["turn"]]
    key = dict(layout=layout, case=f["case"], seed=p["seed"], mode=f["detail"])
    origins = [{**key, **per_origin(p, work, o)} for o in range(3)]
    radius = station_radius(p)
    assert (radius <= 90) == (layout == "compact")
    book = dict(radius_m=radius, delivered=len(deliveries), across_relief=len(inherited),
                decided_after=sum(d["start"] >= RELIEF for d in inherited),
                concurrent_minutes=concurrent, missing=sum(not r["accepted"] for r in p["reports"]),
                peak_staff=max(frame["onDuty"] for frame in p["frames"]),
                moving_legs=len(f["legs"]),
                open_legs=sum(l["stop"] is None for l in f["legs"]))
    total = dict(**key, **per_origin(p, work, None), **book)
    for k in ("opened", *STAGES, "trips", "ride_wait_s", "relay_wait_s", "to_rear_s"):
        assert total[k] == sum(o[k] for o in origins)
    return total, origins


def read_runs(path, layout):
    if (path / "relay-1-entity.json").read_bytes() != (path / "repeat.json").read_bytes():
        raise ValueError("Entity repeat changed")
    rows, origins, examples = [], [], {}
    builds, workload = set(), {}
    for case, seed, mode in keys():
        p = json.loads((path / f"{case}-{seed}-{mode}.json").read_bytes())
        assert (p["field"]["case"], p["seed"], p["field"]["detail"].lower()) == (case, seed, mode)
        builds.add(p["build"])
        jobs = [(x["company"], x["times"][0]) for x in p["cases"]]
        family = (seed, case in ("reserve", "loan"))
        assert workload.setdefault(family, jobs) == jobs
        row, local = summarize(p, layout)
        rows.append(row)
        origins.extend(local)
        if seed == 1:
            examples[f"{case}-{mode}"] = p
    for seed in (1, 2, 3):
        assert [job for job in workload[seed, False] if job[0] == 0] == workload[seed, True]
    assert len(builds) == 1
    print(layout, builds.pop(), len(rows), "checked runs and one exact repeat")
    return rows, origins, examples


def save_csv(path, rows):
    with path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=rows[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def main():
    if not __debug__:
        raise RuntimeError("Do not use -O. The study requires assertions.")
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--rb", type=Path, default=Path("target/release/rb"))
    source.add_argument("--input", type=Path, help="saved ledger directory, including repeat.json")
    parser.add_argument("--layout", choices=("compact", "wide"), default="compact")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    path = args.input or args.out / "runs"
    if not args.input:
        generate(args.rb, path)
    rows, origins, examples = read_runs(path, args.layout)
    save_csv(args.out / "results.csv", rows)
    save_csv(args.out / "origins.csv", origins)
    payload = json.dumps(dict(rows=rows, examples=examples), separators=(",", ":")).encode()
    data = base64.b64encode(gzip.compress(payload, mtime=0)).decode()
    template = (HERE / "template.html").read_text()
    (args.out / "report.html").write_text(template.replace("__LEDGERS__", data))


if __name__ == "__main__":
    main()
