"""Check this round's evidence and make a portable movement comparison."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPLAY = "9e2300b72616690afc08d3b0736bf36e5c812453"
DIRECT = "80e92bab66b6c649f0b4f830081fe498d706e58d"
# scenario, label, reviewed seeds, seed measured again, start second, example person
CASES = [
    ("kommerscheidt", "Kommerscheidt", [1, 4, 5], 5, 1800, 170),
    ("kommerscheidt-real", "Alternate terrain", [1, 4, 5], 4, 600, 146),
    ("la-fiere", "La Fière", [4, 6, 7, 8], 7, 300, 65),
]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def audit_samples(packet, run):
    pos = packet["sample_columns"].index
    receipts = 0
    addressed = 0
    for sample in run["samples"]:
        people, bounds = sample["people"], sample["extent"]
        require(len(people) == len(bounds) == len(run["people"]), "missing records")
        for row, box in zip(people, bounds):
            require(row is not None and box[0] <= box[1] and box[2] <= box[3], "invalid bounds")
        traffic = sample["traffic"]
        require(sum(v["sent"] for v in traffic.values()) == sum(r[pos("sent")] for r in people),
                "sends disagree")
        require(len(sample["orders"]) == sum(r[pos("order_receipts")] for r in people),
                "order receipts disagree")
        for v in traffic.values():
            require(0 <= v["received_clear"] <= v["received"] <= v["sent"], "invalid delivery totals")
            receipts += v["clear_receipts"] + v["partial_receipts"] + v["garbled_receipts"]
        addressed += sum(r[pos("addressed_receipts")] for r in people)
    # Receipt time can fall in a later interval than send time.
    require(receipts == addressed, "incomplete receipt history")


def assemble():
    opinions = json.loads((ROOT / "reviews.json").read_bytes())
    require(opinions["revision"] == REPLAY, "wrong round")
    hashes = {c["case"]: c["sha256"] for c in opinions["cases"]}
    results = []
    for scenario, title, seeds, seed, start, example in CASES:
        case = "1944/" + scenario
        raw = gzip.decompress((ROOT / (case + ".json.gz")).read_bytes())
        require(hashlib.sha256(raw).hexdigest() == hashes[case], "changed packet")
        packet = json.loads(raw)
        require(packet["revision"] == REPLAY and packet["case"] == case, "wrong packet")
        require(packet["seeds"] == [r["options"]["seed"] for r in packet["runs"]] == seeds,
                "different run selection")
        for run in packet["runs"]:
            audit_samples(packet, run)
        run = packet["runs"][seeds.index(seed)]
        tick = json.loads(gzip.decompress((ROOT / "direct" / f"{scenario}.{seed}.json.gz").read_bytes()))
        require(tick.pop("build") == DIRECT[:12] and run["build"] == REPLAY[:12], "wrong builds")
        require(tick.pop("travel_from_s") == start, "wrong observation window")
        travel = tick.pop("travel")
        recorded = {k: v for k, v in run.items() if k not in
                    ("build", "chronology_sha256", "samples", "replay_sha256")}
        require(tick == recorded, "chronologies differ")
        require(len(travel) == len(run["people"]) and all(
            t and t["start_s"] == start and t["ticks"] > 0 for t in travel), "different exposure")
        require(any(s["t"] == start for s in run["samples"]), "missing interval boundary")
        fields = ["track_length_m", "distance_from_scenario_marker_m", "status"]
        indices = [packet["sample_columns"].index(k) for k in fields]
        samples = [dict(t=s["t"], extent=s["extent"], states=s["states"],
                        people=[[r[k] for k in indices] for r in s["people"]])
                   for s in run["samples"]]
        print(f'{scenario} {seed} person {example} from {start} s', travel[example])
        results.append(dict(title=title, scenario=scenario, seed=seed, start=start, example=example,
                            direct=travel, samples=samples))
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    data = json.dumps(assemble(), allow_nan=False, separators=(",", ":")).replace("<", r"\u003c")
    args.out.write_text((ROOT / "template.html").read_text().replace("/*DATA*/", data))
