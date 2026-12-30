"""Build the Quatre Bras comparison from the two review packets and recorded observations."""
import argparse
import csv
import gzip
import hashlib
import io
import json
import math
from collections import Counter
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
REVISION = "97d6a808879d22e4cac0ebff8e4d13a906c5a2dd"
PACK = "d7235dd1579dadeb"
CASES = {"quatre-bras-1815": "42nd", "quatre-bras-1815-69th": "69th"}
SEEDS = [1, 2, 3]
CONDITION = ("well", "wounded", "down", "dead", "out")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read_packet(folder, scenario):
    name = "napoleonic/" + scenario
    raw = gzip.decompress((folder / (name + ".json.gz")).read_bytes())
    packet = json.loads(raw)
    require(packet["schema"] == 1 and packet["case"] == name and packet["revision"] == REVISION
            and packet["reference_limit_s"] == 1800 and packet["seeds"] == SEEDS
            and packet["sample_columns"][:3] == ["distance_from_first_sample_m",
                "distance_from_scenario_marker_m", "status"], "different question or revision")
    require([run["options"]["seed"] for run in packet["runs"]] == SEEDS, "incorrect seeds")
    for run in packet["runs"]:
        stop = run["stop"]
        require(run["hash"] == PACK and run["pack"] == "napoleonic" and run["build"] == REVISION[:12]
                and run["options"]["scenario"] == scenario and stop["end_s"] == run["end_s"]
                and stop["limit_s"] == run["options"]["time_limit_s"] == 1800
                and (not stop["deadline_rule"] or stop["end_s"] >= 1800)
                and run["travel_from_s"] == 600 and run["leader_every_s"] == 60, "wrong experiment")
    return packet, hashlib.sha256(raw).hexdigest()


def verify(data, run):
    """Compare the diagram to each independent five-minute row in the packet."""
    count = len(run["people"])
    require(data["replay_sha256"] == run["replay_sha256"] and data["seed"] == run["options"]["seed"]
            and data["scenario"] == run["options"]["scenario"] and count == len(data["people"])
            and data["end"] == run["end_s"], "recording and packet differ")
    frames = data["frames"]
    times = [f["t"] for f in frames]
    require(times == sorted(set(times)) and times[0] == 1 and times[-1] == run["end_s"]
            and (times[-1] < 600 or 600 in times), "clock incomplete")
    for frame in frames:
        require(len(frame["nerve"]) == count and set(frame["nerve"]) <= set("01234"),
                "incomplete nerve states")
        xy = frame["xy"]
        require(len(xy) == 3 * count and all(type(v) is int for v in xy)
                and all(0 <= k < len(CONDITION) for k in xy[2::3]), "broken map")
    first = frames[0]["xy"]
    for sample in run["samples"]:
        require(sample["t"] in times and len(sample["people"]) == count, "missing packet sample")
        at = frames[times.index(sample["t"])]["xy"]
        for i, row in enumerate(sample["people"]):
            j = 3*i
            d = math.hypot(first[j]-at[j], first[j+1]-at[j+1])/10
            # The packet rounds displacement to a metre and the map positions to 0.1 m.
            require(row and row[2] == CONDITION[at[j+2]] and abs(d-row[0]) < .65,
                    f"condition or displacement mismatch at {sample['t']} s, person {i}")
    for t, kind, who in data["incidents"]:
        require(0 <= t <= data["end"] and kind in ("ridden", "fall", "colour", "prisoner")
                and 0 <= who < count and data["people"][who][0] == 0, "unexpected incident")
    hits = [e for e in data["incidents"] if e[1] in ("ridden", "fall")]
    require([r[:3] for r in data["strikes"]] == hits, "strikes and events differ")
    counts = Counter(i for _, kind, i in hits if kind == "ridden")
    require(data["focus"] == min(counts, key=lambda i: (-counts[i], i), default=None), "wrong focus person")
    for t, _, i, speed, state in data["strikes"]:
        require(math.isfinite(speed) and speed >= 0 and state in
                ("broken", "in his place in square", "out of the ranks", "in the ranks"),
                "invalid strike")
        require(i != data["focus"] or t in times, "missing recorded strike")
    log = data["prisoners"]
    require([[r["t"], "prisoner", r["person"]] for r in log] ==
            [e for e in data["incidents"] if e[1] == "prisoner"] and
            len({r["person"] for r in log}) == len(log), "prisoner counts disagree")
    for row in log:
        by, wound, death = row["captor"], row["first_wound"], row["death"]
        require(((by is None and row["mounted"] is None) or
                 (type(by) is int and 0 <= by < count and data["people"][by][0] == 1 and
                  (row["mounted"] is None or type(row["mounted"]) is bool))) and
                wound == run["people"][row["person"]]["wounded"] and
                (death is None or row["t"] <= death <= run["end_s"]), "invalid prisoner details")
    if "line" in data:
        n = sum(p[0] == 0 for p in data["people"])
        previous = -1
        for t, total, routed, taken in data["line"]:
            require(previous < t < data["end"] and type(t) is int and (previous != -1 or t == 0)
                    and 0 <= routed <= total <= min(n, routed+taken) and 0 <= taken <= total
                    and taken == sum(p["t"] <= t for p in log), "bad line sample")
            previous = t
        require(previous >= 0, "missing line samples")
    for t, unit, _ in data["formation"]:
        require(0 <= t <= data["end"] and 0 <= unit < len(data["units"]), "invalid formation")


def metrics(data, cutoff):
    def seen(mark):
        return mark[0] if mark and mark[0] <= cutoff else None

    def first(kind):
        return next((t for t, _, state in states if kind == state), None)

    states = [r for r in data["formation"] if r[0] <= cutoff]
    events = [r for r in data["incidents"] if r[0] <= cutoff]
    ridden = [i for _, kind, i in events if kind == "ridden"]
    falls = [i for _, kind, i in events if kind == "fall"]
    prisoners = [r for r in data["prisoners"] if r["t"] <= cutoff]
    captured = [r for r in prisoners if r["captor"] is not None]
    dead = {r["person"] for r in prisoners if r["death"] is not None and r["death"] <= cutoff}
    wounded = {r["person"] for r in prisoners if r["first_wound"] is not None and r["first_wound"] <= cutoff}
    strikes = [r for r in data["strikes"] if r[1] == "ridden" and r[0] <= cutoff]
    previous = {}
    close = 0
    for t, _, who, _, _ in strikes:
        if t - previous.get(who, -math.inf) <= 1 + 1e-9:
            close += 1
        previous[who] = t
    contact_stats = {}
    if "contacts" in data:
        rider_by_person = {}
        same = changed = loading = 0
        for h in data["contacts"]:
            if h["falling"] or h["t"] > cutoff:
                continue
            last, by = rider_by_person.get(h["person"], (-math.inf, None))
            if h["t"] - last <= 1 + 1e-9:
                same += int(h["rider"] == by)
                changed += int(h["rider"] != by)
            rider_by_person[h["person"]] = h["t"], h["rider"]
            loading += int(h["reloading"])
        require(close == same + changed, "different number of rapid repeats")
        contact_stats = dict(same_horse_within_one_second=same, other_horse_within_one_second=changed,
                             ridden_while_reloading=loading)
    line_stats = {}
    if "line" in data:
        peak = max((row for row in data["line"] if row[0] < cutoff), key=lambda row: row[1])
        line_stats = dict(peak_routed_or_prisoner=peak[1], peak_sample_s=peak[0],
                          routed_at_peak=peak[2], prisoners_at_peak=peak[3])
    square = {i for _, i, state in states if state == "square" and i in data["companies"]}
    return dict(scenario=data["scenario"], seed=data["seed"], through_s=cutoff,
                first_detection_s=seen(data["detection"]), first_identified_mounted_mark_s=seen(data["identified"]),
                first_charge_s=first("charge"), first_forming_s=first("square_forming"),
                first_square_s=first("square"), companies_ever_in_square=len(square),
                first_ride_down_s=next((t for t, kind, _ in events if kind == "ridden"), None),
                ride_down_events=len(ridden), distinct_ridden_down=len(set(ridden)), falling_horse_events=len(falls),
                colours_taken=sum(kind == "colour" for _, kind, _ in events),
                ridden_in_place=sum(h[4] == "in his place in square" for h in strikes),
                repeated_within_one_second=close, **contact_stats, prisoners=len(prisoners),
                personal_surrenders=len(prisoners) - len(captured), captured_casualties=len(captured),
                captor_observed_mounted=sum(r["mounted"] is True for r in captured),
                captor_mount_unknown=sum(r["mounted"] is None for r in captured),
                prisoners_wounded_before=sum(r["first_wound"] is not None and r["first_wound"] < r["t"]
                                             for r in prisoners),
                prisoners_wounded_same_tick=sum(r["first_wound"] == r["t"] for r in prisoners),
                prisoners_first_wounded_later=sum(r["first_wound"] is not None and
                                                  r["t"] < r["first_wound"] <= cutoff for r in prisoners),
                prisoners_dead=len(dead), prisoners_wound_or_death=len(wounded | dead),
                **line_stats, defenders=sum(p[0] == 0 for p in data["people"]))


def csv_table(rows):
    stream = io.StringIO()
    writer = None
    for row in rows:
        if writer is None:
            writer = csv.DictWriter(stream, row.keys(), lineterminator="\n")
            writer.writeheader()
        writer.writerow(row)
    return stream.getvalue()


def summary(data):
    return csv_table(metrics(r, cutoff) for r in data["runs"]
                     for cutoff in sorted({min(600, r["end"]), r["end"]}))


def company_rows(trial, cutoff):
    """Count distinct people by their original unit, even after they move or fall."""
    companies = trial["companies"]
    require(len(set(companies)) == len(companies), "duplicate company")
    members = {k: [] for k in companies + [None]}
    for i, (side, unit) in enumerate(trial["people"]):
        if side == 0:
            members[unit if unit in companies else None].append(i)
    riders = Counter(p for t, kind, p in trial["incidents"] if t <= cutoff and kind == "ridden")
    prisoners = {r["person"]: r for r in trial["prisoners"] if r["t"] <= cutoff}
    for number, (unit, people) in enumerate(members.items()):
        if not people:
            continue
        hits = [p for p in people if p in riders]
        taken = [p for p in people if p in prisoners]
        captured = sum(prisoners[p]["captor"] is not None for p in taken)
        yield dict(scenario=trial["scenario"], seed=trial["seed"], through_s=cutoff,
                   company=trial["units"][unit] if unit is not None else "Staff",
                   index=number, strength=len(people),
                   ridden_down=len(hits), ride_down_events=sum(riders[p] for p in hits),
                   prisoners=len(taken), personal_surrenders=len(taken)-captured,
                   captured_casualties=captured, both=len(set(hits).intersection(taken)))


def company_counts(data):
    """Use the same numerators and denominators for the comparison and the download."""
    for r in data["runs"]:
        for end in sorted({min(t, r["end"]) for t in (180, 600, 1800)}):
            rows = list(company_rows(r, end))
            expected = metrics(r, end)
            for group, total in (("strength", "defenders"), ("ridden_down", "distinct_ridden_down"),
                                 ("ride_down_events", "ride_down_events"), ("prisoners", "prisoners"),
                                 ("captured_casualties", "captured_casualties")):
                require(sum(row[group] for row in rows) == expected[total],
                        f"company {group} differs from run total")
            yield from rows


def incidents_table(data):
    """A British subject can have multiple strikes, then one prisoner record."""
    stream = io.StringIO()
    columns = ["scenario", "seed", "time_s", "person", "event", "speed_m_s", "position_in_ranks",
               "captor", "captor_observed_mounted", "first_wound_s", "death_s",
               "rider", "posture_at_impact", "reloading", "facing_offset_rad",
               "person_east_m", "person_north_m", "horse_east_m", "horse_north_m"]
    writer = csv.DictWriter(stream, columns, lineterminator="\n")
    writer.writeheader()
    for trial in data["runs"]:
        hits = iter(trial["strikes"])
        contacts = iter(trial.get("contacts", []))
        records = iter(trial["prisoners"])
        for t, kind, person in trial["incidents"]:
            row = dict(scenario=trial["scenario"], seed=trial["seed"], time_s=t, person=person, event=kind)
            if kind in ("ridden", "fall"):
                _, _, _, speed, state = next(hits)
                row.update(speed_m_s=speed, position_in_ranks=state)
                if "contacts" in trial:
                    h = next(contacts)
                    row.update(rider=h["rider"], speed_m_s=h["speed_m_s"], posture_at_impact=h["posture"],
                               reloading=h["reloading"], facing_offset_rad=h["facing_offset_rad"],
                               person_east_m=h["person_at"][0], person_north_m=h["person_at"][1],
                               horse_east_m=h["horse_at"][0], horse_north_m=h["horse_at"][1])
            if kind == "prisoner":
                record = next(records)
                by = record["captor"]
                row.update(event="capture" if by is not None else "surrender", captor=by,
                           captor_observed_mounted=record["mounted"],
                           first_wound_s=record["first_wound"], death_s=record["death"])
            writer.writerow(row)
    return stream.getvalue()


def assemble(folder=HERE, source=None):
    if source is None:
        data = json.loads(gzip.decompress((folder / "observations.json.gz").read_bytes()))
        require(data["version"] == 1 and data["revision"] == REVISION
                and len(data["runs"]) == len(CASES) * len(SEEDS), "wrong set of observations")
    else:
        collect = runpy.run_path(str(HERE / "collect.py"))["collect"]
        data = dict(version=1, revision=REVISION, packets={}, runs=[])
    for number, scenario in enumerate(CASES):
        packet, sha = read_packet(folder, scenario)
        if source is not None:
            data["packets"][scenario] = sha
            data["runs"].extend(collect(packet, source))
        require(data["packets"][scenario] == sha, "packet digest mismatch")
        offset = number * len(SEEDS)
        for i, run in enumerate(packet["runs"]):
            verify(data["runs"][offset+i], run)
    return data


def add_inspection(data, folder=HERE, source=None, inspection=None):
    """Use a separate archive so the original six records never depend on the new observer."""
    survey = runpy.run_path(str(HERE / "contacts.py"))
    if source is None:
        review = json.loads(gzip.decompress((folder / "inspection.json.gz").read_bytes()))
        require(review["version"] == 1 and review["revision"] == REVISION
                and len(review["runs"]) == len(data["runs"]), "different inspection")
    else:
        require(inspection is not None, "supply --inspection with the instrumented recordings")
        review = dict(version=1, revision=REVISION, runs=[])
    for number, scenario in enumerate(CASES):
        packet = read_packet(folder, scenario)[0]
        for i, run in enumerate(packet["runs"]):
            index = number * len(SEEDS) + i
            trial = data["runs"][index]
            # Only four repeats were completed. Never infer a rider from
            # the closest position on the other two recordings.
            inspected = scenario.endswith("69th") or trial["seed"] == 1
            if source is not None:
                review["runs"].append(survey["collect"](trial, run, source, inspection) if inspected else None)
            if not inspected:
                require(review["runs"][index] is None, "unexpected extra observation")
                continue
            detail = review["runs"][index]
            survey["verify"](trial, detail, PACK)
            trial["contacts"] = detail["contacts"]
            if detail["motion"]:
                trial["ticks"] = survey["inspect_ticks"](detail["contacts"], detail["motion"])
    require(len({r["build"] for r in review["runs"] if r}) == 1, "mixed inspection builds")
    return review


def payload(obj):
    return json.dumps(obj, separators=(",", ":"), allow_nan=False, ensure_ascii=False)


def export(dest, folder=HERE, source=None, inspection=None, recordings=None):
    data = assemble(folder, source)
    original = payload(data) if source is not None else None
    observations = add_inspection(data, folder, source, inspection)
    ticks = next(r["ticks"] for r in data["runs"] if "ticks" in r)
    data["groups"] = list(company_counts(data))
    tables = {"companies.csv": csv_table(data["groups"]), "summary.csv": summary(data), "incidents.csv": incidents_table(data),
              "posture.csv": runpy.run_path(str(HERE / "contacts.py"))["ticks_table"](ticks)}
    template = (HERE / "chart.html").read_text(encoding="utf-8")
    require(template.count("/*RUNS*/null") == 1, "missing observations placeholder")
    if source is None:
        for name, text in tables.items():
            require((folder / name).read_text() == text, f"{name} changed")
    dest.mkdir(parents=True, exist_ok=True)
    if recordings is not None:
        runpy.run_path(str(HERE / "replays.py"))["write"](
            dest, recordings, CASES, data["runs"], observations["runs"])
        data["viewer"] = True
    if source is not None:
        (dest / "observations.json.gz").write_bytes(gzip.compress(original.encode(), mtime=0))
        (dest / "inspection.json.gz").write_bytes(gzip.compress(payload(observations).encode(), mtime=0))
    for name in CASES:
        packet = folder / "napoleonic" / (name + ".json.gz")
        path = dest / (CASES[name] + ".json.gz")
        path.write_bytes(packet.read_bytes())
    for name, text in tables.items():
        (dest / name).write_text(text, encoding="utf-8")
    (dest / "index.html").write_text(template.replace("/*RUNS*/null", payload(data).replace("<", r"\u003c")),
                                     encoding="utf-8")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out", required=True, type=Path, help="folder for the portable study and packet copies")
    p.add_argument("--packets", type=Path, default=HERE, help="root of the battle-review packets")
    p.add_argument("--replays", type=Path, help="reconstruct observations from matching replay files")
    p.add_argument("--inspection", type=Path, help="four matching reruns with horse contacts and one motion trace")
    p.add_argument("--recordings", type=Path, help="include four verified observer replays in two standalone viewers")
    args = p.parse_args()
    if bool(args.inspection) != bool(args.replays):
        p.error("use --inspection and --replays together")
    try:
        export(args.out, args.packets, args.replays, args.inspection, args.recordings)
        print(f"Verified six runs. Open {args.out / 'index.html'}")
    except (OSError, ValueError, KeyError, IndexError) as error:
        sys.exit(f"Quatre Bras: {error}")
