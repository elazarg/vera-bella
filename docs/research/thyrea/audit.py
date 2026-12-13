"""Check the diagnostic against the original and recover order explanations."""

import argparse
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def verify(original, diagnostic):
    expected = json.loads((HERE / "results.json").read_text())["replay_sha256"]
    if hashlib.sha256(original).hexdigest() != expected:
        raise ValueError("First replay hash differs from the saved result")
    first, check = json.loads(original), json.loads(diagnostic)
    build = check["meta"]["build"]
    for r in first, check:
        del r["meta"]["build"]
        del r["reasons"]
        r["trace"] = [row for row in r["trace"] if row[1] != "reason"]
    if first != check:
        raise ValueError("A field other than build ID or reason text/rows changed")
    return build


def orders(replay):
    reasons = {(t, i): replay["reasons"][idx]
               for t, kind, i, _, idx, _ in replay["trace"] if kind == "reason"}
    for msg in replay["msgs"]:
        t, i = msg["t"], msg["from"]
        why = reasons.get((t, i), "")
        if "orders the retreat" in why:
            yield dict(time_s=t, side=replay["persons"][i]["side"], sender=i, reason=why)


def snapshot(r, frame):
    states = ("steady", "pinned", "shaken", "routed", "falling_back")
    for side in (0, 1):
        active = [p for person, p in zip(r["persons"], frame["p"])
                  if person["side"] == side and p[2] < 2]
        yield dict(side=side, in_play=len(active),
                   **{state: sum(p[3] == k for p in active) for k, state in enumerate(states)})


def audit(original, diagnostic):
    build = verify(original, diagnostic)
    r = json.loads(diagnostic)
    messages = list(orders(r))
    if {m["side"] for m in messages} != {0, 1}:
        raise ValueError("Missing withdrawal order")
    first_surrender = min(e[0] for e in r["events2"] if e[1] == "surrender")
    return dict(diagnostic_build=build, diagnostic_sha256=hashlib.sha256(diagnostic).hexdigest(),
                frames_verified=len(r["frames"]), side_names=["Argos", "Sparta"],
                orders=messages, first_surrender_s=first_surrender,
                snapshots={int(f["t"]): list(snapshot(r, f)) for f in r["frames"]
                           if f["t"] in {m["time_s"] for m in messages} | {97, 240}})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path)
    parser.add_argument("diagnostic", type=Path)
    args = parser.parse_args()
    print(json.dumps(audit(args.original.read_bytes(), args.diagnostic.read_bytes()), indent=2))
