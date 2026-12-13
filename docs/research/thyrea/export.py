"""Extract only 1 Hz positions, sides and status from the frozen replay."""

import argparse
import base64
import hashlib
import json
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent
FREEZE = "90b9926ba68c50a5727f0a831c08b52fb0938969"


def close_pair(points, sides):
    """At most two metres in the rounded v1 coordinates, including all statuses."""
    grid = {}
    for (x, y, _), side in zip(points, sides):
        i, j = x // 20, y // 20
        for a in range(i - 1, i + 2):
            for b in range(j - 1, j + 2):
                for u, v in grid.get((a, b, 1 - side), ()):
                    if (x - u)**2 + (y - v)**2 <= 400:
                        return True
        grid.setdefault((i, j, side), []).append((x, y))
    return False


def project(raw):
    replay = json.loads(raw)
    meta = replay["meta"]
    sides = [p["side"] for p in replay["persons"]]
    if (meta["scenario"], meta["seed"], meta["hz"]) != ("thyrea", 1, 2):
        raise ValueError("Unexpected replay")
    if sorted(sides) != [0] * 300 + [1] * 300:
        raise ValueError("Check rosters and side IDs")
    frames = replay["frames"]
    if meta["build"] != FREEZE[:12] or meta["pack_hash"] != "7d190dd8248167f0":
        raise ValueError("Unexpected engine or data revision")
    if [f["t"] for f in frames] != list(range(1, 241)):
        raise ValueError("Expected 240 consecutive snapshots")
    if any(not replay["units"][p["unit"]]["name"].startswith(("Argos", "Sparta")[p["side"]])
           for p in replay["persons"]):
        raise ValueError("Check side labels")
    # The occurrence time names the start of the engine step. A snapshot at
    # exactly that time is still pre-step. Preserve pre-existing down states.
    surrendered = {e[2]: e[0] for e in replay["events2"] if e[1] == "surrender"}
    tape = bytearray(sides)
    first = None
    morale = []
    for frame in frames:
        points = [(round(x*10), round(y*10), status) for x, y, status, *_ in frame["p"]]
        if len(points) != len(sides):
            raise ValueError("Missing person")
        if first is None and close_pair(points, sides):
            first = frame["t"]
        # Keep condition and current nerve independent, and only count the
        # latter among those still in play. Surrender freezes prior nerve.
        active = [[0] * 5 for _ in range(2)]
        for i, (x, y, status) in enumerate(points):
            if status < 2:
                active[sides[i]][frame["p"][i][3]] += 1
            if surrendered.get(i, frame["t"]) < frame["t"]:
                if status != 2:
                    raise ValueError("Surrender event disagrees with down status")
                status = 4
            tape.extend(struct.pack("<hhB", x, y, status))
        morale.append(active)
    counts = {
        name: dict(zip(("unhurt", "wounded", "down", "dead"),
                       [sum(s == i and p[2] == k for p, s in zip(points, sides))
                        for k in range(4)]))
        for i, name in enumerate(("Argos", "Sparta"))
    }
    result = dict(freeze=FREEZE, replay_sha256=hashlib.sha256(raw).hexdigest(),
                  **{k: meta[k] for k in ("scenario", "pack_hash", "seed", "hz")},
                  start_s=frames[0]["t"], end_s=frames[-1]["t"],
                  samples=len(frames), first_within_2m_s=first, final=counts)
    result["surrendered_within_down"] = {
        name: sum(sides[j] == i for j in surrendered)
        for i, name in enumerate(("Argos", "Sparta"))
    }
    return result, morale, base64.b64encode(tape).decode("ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("replay", type=Path)
    parser.add_argument("html", type=Path)
    args = parser.parse_args()
    result, morale, tape = project(args.replay.read_bytes())
    html = (HERE / "template.html").read_text()
    html = html.replace("__MORALE__", json.dumps(morale))
    args.html.write_text(html.replace("__RESULT__", json.dumps(result)).replace("__TAPE__", tape))
    print(json.dumps(result, indent=2))
