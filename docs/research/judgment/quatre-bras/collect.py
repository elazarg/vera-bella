"""Extract recorded moments and positions from the replays bound to the review packets."""
from bisect import bisect_right
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import sys

TOOLS = Path(__file__).resolve().parents[4] / "tools"
sys.path.insert(0, str(TOOLS))
from panel_audit import require  # noqa: E402

review = runpy.run_path(str(TOOLS / "battle-review"))
CONDITION = ("well", "wounded", "down", "dead", "out")
TIMES = (1, 30, 60, 90, 105, 120, 135, 150, 180, 210, 240, 300, 450, 600, 900, 1200, 1500, 1800)


def contact(replay, sides):
    """Detection can precede an identified contact. Test the flags as the viewer does."""
    pair = next(([t, who, other] for t, kind, side, who, other, *_ in replay["moments"]
                 if side == 0 and kind == "sight"), None)
    marks = replay.get("ebel", [])
    require(len(marks) % 8 == 0, "incomplete contact")
    first = known = None
    for i in range(0, len(marks), 8):
        t, holder, key, flags = marks[i:i+4]
        if flags < 0 or sides[holder] != 0 or not 0 <= key < len(sides) or sides[key] != 1:
            continue
        if pair and [holder, key] == pair[1:] and first is None:
            first = [t, flags]
        # Live, mounted, side identified. Exclude reports and sound-only contacts.
        # 'Live' can include a sighting retained for several seconds.
        if flags & 49 == 49 and not flags & 10:
            if known is None or t < known[0]:
                known = [t, holder, key]
        if known is not None and first is not None:
            break
    return dict(detection=pair, first_mark=first, identified=known)


def commands(replay, sides):
    """Follow the opening code for line from each sender to its addressed recipients."""
    words = {m["id"]: m for m in replay["msgs"] if m["t"] <= 3 and m["ch"] == "shout"
             and sides[m["from"]] == 0 and m["text"].endswith(": Code 11")}
    received = {mid: [] for mid in words}
    for t, kind, who, mid, value, detail, *_ in replay["trace"]:
        if kind == "recv" and mid in words and detail == "a":
            require(value in (0, 1, 2) and t >= words[mid]["t"], "invalid command receipt")
            received[mid].append([t, who, value])
    return [dict(t=m["t"], sender=m["from"], to=m["to"], id=mid, heard=received[mid])
            for mid, m in words.items()]


def incidents(replay, sides):
    """The kernel counts two different kinds of knockdown. Preserve repeat victims."""
    rows = []
    for t, kind, who, _, text in replay["events2"]:
        if kind not in ("horse", "surrender") or not 0 <= who < len(sides) or sides[who] != 0:
            continue
        if kind == "surrender":
            event = "prisoner"
        elif ": ridden down at " in text:
            event = "ridden"
        elif ": struck by a falling horse at " in text:
            event = "fall"
        elif ": colour of " in text and text.endswith(" taken"):
            event = "colour"
        else:
            continue
        rows.append([t, event, who])
    return sorted(rows, key=lambda e: e[0])


def log_prisoners(raw, run, replay):
    """Pair every prisoner in event order, including the opposing force.

    At this revision the immediate next log line is a note naming a
    captor only in the capture path. The replay does not retain this note.
    """
    lines = raw.decode("utf-8").splitlines()
    head = f'# build {run["build"]} · pack {run["pack"]} {run["hash"]}'
    require(lines[0] == head and lines[1].startswith("# options-json ") and
            json.loads(lines[1].removeprefix("# options-json ")) == run["options"],
            "different log settings or revision")
    require(f'  outcome: {run["end"]} after {run["end_s"]:.0f} s' in lines,
            "wrong stop in detailed log")
    records = []
    for i, line in enumerate(lines):
        match = re.fullmatch(r"\s*(\d+):(\d+\.\d)\s+(SURRENDER|NOTE)\s+(.+)", line)
        if not match:
            continue
        minute, second, action, text = match.groups()
        t = 60 * int(minute) + float(second)
        if action == "SURRENDER":
            records.append([t, text, None, line])
        elif text.startswith("taken prisoner by #"):
            require(records and abs(records[-1][0] - t) < .01 and records[-1][2] is None
                    and lines[i-1] == records[-1][3], "captor without a matching prisoner")
            records[-1][2] = int(text.removeprefix("taken prisoner by #"))
    events = [e for e in replay["events2"] if e[1] == "surrender"]
    require(len(events) == len(records), "different prisoner count in log and replay")
    result = []
    seen = set()
    people = replay["persons"]
    deaths = {i:t for t, kind, i, _, _ in replay["events2"] if kind == "died"}
    for (t, _, who, _, name), (at, label, by, _) in zip(events, records):
        require(abs(at - t) < .01 and label == name and who not in seen, "different prisoner in log and replay")
        seen.add(who)
        mounted = None
        if by is not None:
            require(0 <= by < len(people) and people[by]["side"] != people[who]["side"],
                    "bad captor index or side")
            # hstat is a change log of the sampled value. The exact
            # posture in the tick of the event is not in this replay.
            mounted = next((bool(m[4]) for m in reversed(replay["hstat"]) if m[1] == by and m[0] <= t), None)
        if people[who]["side"] == 0:
            result.append(dict(t=t, person=who, captor=by, mounted=mounted,
                               first_wound=run["people"][who]["wounded"], death=deaths.get(who)))
    return sorted(result, key=lambda row: row["t"])


def strikes(replay, sides):
    """Retain the speed and the kernel's own description of position in the ranks."""
    rows = []
    for t, kind, who, _, text in replay["events2"]:
        if kind != "horse" or not 0 <= who < len(sides) or sides[who] != 0:
            continue
        item = re.search(r": (ridden down|struck by a falling horse) at ([\d.]+) m/s \(([^)]+)\)$", text)
        if item:
            cause, speed, state = item.groups()
            rows.append([t, "ridden" if cause == "ridden down" else "fall", who, float(speed), state])
    return sorted(rows, key=lambda row: row[0])


def focus(hits):
    counts = Counter(row[2] for row in hits if row[1] == "ridden")
    return min(counts, key=lambda who: (-counts[who], who), default=None)


def line_probes(events, sides, end):
    """The kernel samples after events at ticks 0, 10, 20, ... before advancing the clock."""
    changes = [e for e in events if e[1] in ("surrender", "nerve") and sides[e[2]] == 0]
    require(all(a[0] <= b[0] for a, b in zip(changes, changes[1:])), "unordered nerve changes")
    routed, out, series = set(), set(), []
    i = 0
    t = 0
    while t < end:
        while i < len(changes) and changes[i][0] <= t:
            _, kind, who, _, text = changes[i]
            if kind == "surrender":
                out.add(who)
            elif text.endswith(" is Broken"):
                routed.add(who)
            else:
                require(text.split(" is ")[-1] in ("Steady", "Shaken", "Pinned", "FallingBack"),
                        "unrecognised nerve state")
                routed.discard(who)
            i += 1
        values = [len(routed | out), len(routed), len(out)]
        if not series or series[-1][1:] != values:
            series.append([t, *values])
        t += 1
    return series


def group_times(prisoners, end):
    """Show the two largest groups of personal surrenders and the surrounding positions."""
    clocks = Counter(p["t"] for p in prisoners if p["captor"] is None)
    return {t+offset for t, n in clocks.most_common(2) if n > 1
            for offset in range(-12, 2) if 1 <= t+offset <= end}


def positions(replay, times):
    """Sample the same piecewise linear tracks as the viewer, rounded to a decimetre."""
    tracks = review["recorded_tracks"](replay["frames2"], len(replay["persons"]))
    require(replay["meta"].get("track_err_m", 0) > 0, "expected position keys")
    frames = [dict(t=t, xy=[], nerve=[]) for t in times]
    for track in tracks:
        stamps = [r[0] for r in track]
        require(stamps and stamps == sorted(stamps) and stamps[0] <= times[0],
                "missing opening position or invalid keys")
        for frame in frames:
            t = frame["t"]
            j = bisect_right(stamps, t) - 1
            x, y, status, _, nerve = review["at_time"](track, j, t, True)
            frame["xy"].extend([round(x), round(y), CONDITION.index(status)])
            frame["nerve"].append(str(review["NERVE"].index(nerve)))
    for frame in frames:
        frame["nerve"] = "".join(frame["nerve"])
    return frames


def extract(replay, prisoners):
    meta, units, people = replay["meta"], replay["units"], replay["persons"]
    names = [u["name"] for u in units]
    sides = [p["side"] for p in people]
    count = Counter(sides)
    require(meta["attacker"] == 1 and set(count) == {0, 1} and
            all(units[p["unit"]]["side"] == p["side"] for p in people), "unexpected forces")
    infantry = next(i for i, name in enumerate(names) if name in ("42nd Highlanders", "69th Foot"))
    cavalry = next(i for i, name in enumerate(names) if name in ("5e Lanciers", "8e Cuirassiers"))
    companies = [i for i, u in enumerate(units) if u["parent"] == infantry]
    require(len(companies) == 10 and units[cavalry]["side"] == 1, "unexpected companies")
    end = replay["duration"]
    formation = replay["uform"]
    events = incidents(replay, sides)
    hits = strikes(replay, sides)
    subject = focus(hits)
    line = line_probes(replay["events2"], sides, end)
    require([h[:3] for h in hits] == [e for e in events if e[1] in ("ridden", "fall")],
            "missing strike details")
    require([[row["t"], "prisoner", row["person"]] for row in prisoners]
            == [e for e in events if e[1] == "prisoner"], "unmatched prisoner")
    sight = contact(replay, sides)
    times = {t for t in TIMES if t <= end} | {end}
    for action in ("charge", "square_forming", "square"):
        t = next((t for t, _, state in formation if state == action), None)
        if t is not None and 1 <= t <= end:
            times.add(t)
    for event in ("ridden", "fall", "colour", "prisoner"):
        t = next((t for t, kind, _ in events if kind == event), None)
        if t is not None and 1 <= t <= end:
            times.add(t)
    # The next full replay second follows this probe by nine more ticks.
    peak = max(line, key=lambda p: p[1])[0]
    times.add(min(end, peak+1))
    times.update(group_times(prisoners, end))
    times.update(h[0] for h in hits if h[2] == subject and 1 <= h[0] <= end)
    for automatic in (True, False):
        event = next((r for r in prisoners if (r["captor"] is not None) == automatic), None)
        if event and 1 <= event["t"] <= end:
            times.add(event["t"])
    if sight["identified"] and 1 <= sight["identified"][0] <= end:
        times.add(sight["identified"][0])
    return dict(seed=meta["seed"], end=end, scenario=meta["scenario"],
                map=[replay["terrain"]["w"], replay["terrain"]["h"]],
                infantry=infantry, cavalry=cavalry, companies=companies, units=names,
                people=[[p["side"], p["unit"]] for p in people],
                strikes=hits, focus=subject, prisoners=prisoners, line=line,
                words=commands(replay, sides), formation=formation, incidents=events,
                frames=positions(replay, sorted(times)), **sight)


def collect(packet, folder):
    result = []
    for run in packet["runs"]:
        name, seed = (run["options"][k] for k in ("scenario", "seed"))
        path = folder / f"replay-{name}.{seed}.json"
        raw = path.read_bytes()
        require(sha256(raw).hexdigest() == run["replay_sha256"], f"replay changed for {name} seed {seed}")
        replay = json.loads(raw)
        del raw
        timeline = (folder / f"{name}.{seed}.timeline").read_bytes()
        prisoners = log_prisoners(timeline, run, replay)
        evidence = extract(replay, prisoners)
        del replay
        result.append(dict(replay_sha256=run["replay_sha256"], **evidence))
    return result
