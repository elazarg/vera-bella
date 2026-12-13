"""Check paired day traces, summarize across seeds and build a self-contained viewer."""
import argparse
import base64
import json
import struct
from pathlib import Path
from statistics import mean

CHANNELS = ["Private", "Neighbours", "Reports", "Memory", "Confirmed"]
METRICS = ["interrupted_pct", "agreement_pp", "joint_pp"]


def key(row):
    return row["alternative"], row["channel"], row["seed"]


def trace(r, size, split):
    frames, sample = r["frames"], r["sample"]
    assert len(frames) == 157 and len(sample) == 156
    assert sum(map(sum, frames)) == r["interruptions"]
    starts = []
    for counts, roster in zip(split, (105, 86)):
        for n, t in zip(counts, (330, 540, 630)):
            starts.extend([t] * n)
        starts.extend([1020] * (roster - sum(counts)))
    for k, f in enumerate(frames):
        assert len(f) == 191
        assert all(0 <= n <= size and (not n or t < 240 + k * 5)
                   for n, t in zip(f, starts))
    last, status, mask = 0, -1, 0
    for k, (before, msg, heard, old, used, after) in enumerate(sample):
        assert 0 <= after < 1024 and 0 <= heard < 1024
        assert last == before and status == old
        assert after.bit_count() <= frames[k + 1][0] <= size - 10 + after.bit_count()
        assert msg in (-1, 0, 1) and (msg == -1) == (heard == 0)
        if k <= 18 or r["channel"] in CHANNELS[:2]:
            assert heard == 0
        if r["channel"] == "Confirmed":
            assert used == mask & ((mask << 1) | (mask >> 9))
        elif r["channel"] == "Memory":
            assert used & ~mask == 0
        else:
            assert used == 0
        last, status, mask = after, msg, heard
    raw = b"".join(struct.pack("<191H", *f) for f in frames)
    return {"frames": base64.b64encode(raw).decode(), "sample": sample}


def scores(row):
    n = row["eligible_pairs"]
    assert 0 <= row["joint_starts"] <= n and 0 <= row["expected_starts"] <= n
    return [100 * row["interruptions"] / row["person_steps"], 100 * row["excess"],
            100 * (row["joint_starts"] - row["expected_starts"]) / n]


def summary(values):
    return dict(zip(METRICS, (round(mean(v), 8) for v in zip(*values))))


def analyse(data, size, count, earlier):
    assert data["schema"] == 3 and data["size"] == size
    assert data["totals"] == [105, 86] and data["open"] == [330, 540, 630]
    assert (data["start"], data["step"], data["end"]) == (240, 5, 1020)
    assert data["split"] == [[35, 35, 35], [28, 29, 29]] and data["alt"] == [35, 24, 24]
    rows = {key(r): r for r in data["runs"]}
    assert len(rows) == len(data["runs"]) == count * 10
    if earlier:
        assert earlier["schema"] == 2 and earlier["size"] == size
        assert len({key(r) for r in earlier["runs"]}) == count * 8
        for r in earlier["runs"]:
            assert r["channel"] != "Memory"
            assert all(rows[key(r)][field] == v for field, v in r.items())
    result, payload = {}, {}
    for alt in (False, True):
        split = [data["alt"] if alt else data["split"][0], data["split"][1]]
        exposure = size * sum((a+b) * ((1020-t)//5)
                              for a, b, t in zip(*split, data["open"]))
        arm = {"seeds": count, "split": split, "person_steps": exposure,
               "means": {}, "paired": {}}
        values = {}
        for ch in CHANNELS:
            v = []
            for seed in range(1, count+1):
                r = rows[alt, ch, seed]
                assert r["person_steps"] == exposure and 0 <= r["interruptions"] <= exposure
                assert 0 <= r["confirmations"] <= r["retained"] <= r["receipts"] <= exposure
                assert bool(r["confirmations"]) == (ch == "Confirmed")
                assert bool(r["retained"]) == (ch in CHANNELS[3:])
                assert bool(r["receipts"]) == (ch in CHANNELS[2:])
                v.append(scores(r))
                if seed == 1:
                    payload[f"{size}-{int(alt)}-{ch}"] = trace(r, size, split)
            values[ch] = v
            arm["means"][ch] = summary(v)
        for a, b in [("Neighbours", "Private"), ("Reports", "Neighbours"),
                     ("Confirmed", "Reports"), ("Confirmed", "Memory"), ("Confirmed", "Private")]:
            diffs = [[x-y for x, y in zip(l, r)] for l, r in zip(values[a], values[b])]
            arm["paired"][a+" minus "+b] = {
                "mean": summary(diffs),
                "joint_range_pp": [round(f(d[-1] for d in diffs), 8) for f in (min, max)],
                "positive_joint": sum(d[-1] > 0 for d in diffs)}
        result[str(int(alt))] = arm
    return result, payload


def main():
    if not __debug__:
        raise RuntimeError("Run without -O to check the traces")
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("folder", type=Path)
    p.add_argument("--compare", type=Path, help="Earlier four-condition runs at dba7019")
    p.add_argument("--html", type=Path)
    args = p.parse_args()
    results, traces = {}, {}
    for n in (600, 800, 1000):
        def read(folder):
            return json.loads((folder / f"{n}.json").read_text())
        results[n], t = analyse(read(args.folder), n, 16 if n == 800 else 1,
                                read(args.compare) if args.compare else None)
        traces.update(t)
    if args.html:
        payload = json.dumps([results, traces], separators=(",", ":"))
        template = Path(__file__).with_name("template.html").read_text()
        assert template.count("__PAYLOAD__") == 1
        args.html.write_text(template.replace("__PAYLOAD__", payload))
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
