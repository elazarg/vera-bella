"""Pair a second observer with each archived Quatre Bras trial."""
from bisect import bisect_right
import csv
import hashlib
import io
import json
import math
from pathlib import Path
import runpy
import sys

TOOLS = Path(__file__).resolve().parents[4] / "tools"
sys.path.insert(0, str(TOOLS))
from panel_audit import require  # noqa: E402

REVIEW = runpy.run_path(str(TOOLS / "battle-review"))
SUBJECT = ("quatre-bras-1815-69th", 1, 384)


def read(path):
    raw = path.read_bytes()
    return json.loads(raw), hashlib.sha256(raw).hexdigest()


def compare_replays(before, after, prisoners):
    """Only the build and the prisoner annotations may differ in shared fields."""
    require(set(after) - set(before) <= {"horse_contacts", "prisoners"}, "unexpected recording fields")
    require(before["meta"] == dict(after["meta"], build=before["meta"]["build"]), "different metadata")
    for key in before:
        if key not in ("meta", "events2"):
            require(before[key] == after[key], f"changed {key} in recording")
    old, new = before["events2"], after["events2"]
    require(len(old) == len(new), "different event count")
    records = iter(prisoners)
    for a, b in zip(old, new):
        if a[1] != "surrender":
            require(a == b, "different event")
            continue
        p = next(records, None)
        require(p and a[:3] == b[:3] and (p["t"], p["person"]) == (a[0], a[2]),
                "different prisoner, clock or order")
        by = p["captor"]
        require(b[3] == (-1 if by is None else by) and
                (b[4].endswith(" surrenders") if by is None else " taken prisoner by " in b[4]),
                "wrong capture annotation")
    require(next(records, None) is None, "extra prisoner")


def collect(trial, packet_run, parent, extra):
    """Check all shared fields of both full exports before taking excerpts."""
    name = f'{trial["scenario"]}.{trial["seed"]}.json'
    run, chronology = read(extra / name)
    old, digest = read(parent / name)
    require(digest == packet_run["chronology_sha256"], "wrong original chronology")
    omit = {"build", "horse_contacts", "prisoners", "motion"}
    require({k:v for k, v in run.items() if k not in omit} ==
            {k:v for k, v in old.items() if k not in omit}, f"{name} different chronology")
    old, digest = read(parent / ("replay-" + name))
    require(digest == packet_run["replay_sha256"], "wrong original replay")
    replay, recording = read(extra / ("replay-" + name))
    require(replay["meta"]["build"] == run["build"] and
            run.get("prisoners", []) == replay.get("prisoners", []) and
            run.get("horse_contacts", []) == replay.get("horse_contacts", []),
            "observer and recording disagree")
    REVIEW["check_contacts"](run, name, replay)
    compare_replays(old, replay, run.get("prisoners", []))
    sides = [p[0] for p in trial["people"]]
    original = [{k:r[k] for k in ("t", "person", "captor")} for r in trial["prisoners"]]
    require(original == [p for p in run.get("prisoners", []) if sides[p["person"]] == 0],
            "prisoner identities or captors changed")
    riders = {h[0] for h in replay["horses"]}
    hits = [h for h in run.get("horse_contacts", []) if sides[h["person"]] == 0]
    require(all(h["rider"] in riders for h in hits), "unknown horse")
    return dict(scenario=trial["scenario"], seed=trial["seed"], parent_replay_sha256=digest,
                build=run["build"], pack=run["hash"], chronology_sha256=chronology, replay_sha256=recording,
                contacts=hits, motion=run.get("motion"))


def verify(trial, extra, pack):
    require((trial["scenario"], trial["seed"], trial["replay_sha256"]) ==
            (extra["scenario"], extra["seed"], extra["parent_replay_sha256"]) and extra["pack"] == pack,
            "wrong inspection")
    for name in ("chronology_sha256", "replay_sha256"):
        sha = extra[name]
        require(len(sha) == 64 and all(c in "0123456789abcdef" for c in sha), "bad inspection digest")
    contacts = extra["contacts"]
    require(len(contacts) == len(trial["strikes"]), "missing horse contacts")
    for h, (t, kind, who, speed, state) in zip(contacts, trial["strikes"]):
        by = h["rider"]
        require(type(by) is int and 0 <= by < len(trial["people"]) and by != who and
                (h["falling"] or trial["people"][by][0] == 1) and
                t == h["t"] and who == h["person"] and h["falling"] is (kind == "fall") and
                h["speed_m_s"] >= 0 and abs(h["speed_m_s"] - speed) <= .050001 and
                h["posture"] in ("Standing", "Kneeling") and
                all(type(h[k]) is bool for k in ("reloading", "in_square", "broken")) and
                (state == "broken") == h["broken"] and
                (state == "in his place in square") == (h["in_square"] and not h["broken"]) and
                all(len(h[k]) == 2 and all(map(math.isfinite, h[k])) for k in ("person_at", "horse_at")) and
                0 <= h["facing_offset_rad"] <= math.pi + 1e-9,
                f"invalid contact for person {who} at {t} s")
    motion = extra["motion"]
    if (trial["scenario"], trial["seed"]) != SUBJECT[:2]:
        require(motion is None, "unexpected motion subject")
        return
    require(motion and motion["person"] == SUBJECT[2] == trial["focus"] and
            "decisions" in motion and "refusals" in motion, "missing observer")
    REVIEW["check_motion"](dict(people=trial["people"], end_s=trial["end"], motion=motion), "Quatre Bras")


def inspect_ticks(contacts, motion):
    """Contact time is the start of a tick. Samples are changes at its boundaries."""
    samples = motion["samples"]
    times = [r["t"] for r in samples]
    decisions = {r["t"]:r for r in motion["decisions"]}
    rows = []
    for h in contacts:
        if h["person"] != motion["person"] or h["falling"]:
            continue
        t = h["t"]
        start = samples[bisect_right(times, t)-1]
        end = samples[bisect_right(times, round(t+.1, 1))-1]
        choice = decisions.get(t)
        requested = [a["to"] for a in choice["requests"] if a["kind"] == "posture"] if choice else []
        refusals = [r["why"] for r in motion["refusals"] if r["t"] == t and r["kind"] == "posture"]
        rows.append(dict(time_s=t, person=h["person"], rider=h["rider"], speed_m_s=h["speed_m_s"],
                         before=start["posture"], activity_before=start["activity"],
                         observed=choice["posture"] if choice else None, requested=" / ".join(requested),
                         refused=" / ".join(refusals), at_impact=h["posture"], reloading=h["reloading"],
                         after=end["posture"], activity_after=end["activity"],
                         busy_until_s_before=start["busy_until_s"], busy_until_s_after=end["busy_until_s"],
                         facing_offset_rad=h["facing_offset_rad"]))
    return rows


def ticks_table(rows):
    stream = io.StringIO()
    writer = csv.DictWriter(stream, rows[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue()
