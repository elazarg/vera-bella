"""Separate observable messages, people and orders. Never fit them as field data."""
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def communication(r):
    if r["schema_version"] != 3:
        raise ValueError("Expected a v3 order trace")
    messages = {m["id"]: m for m in r["msgs"]}
    if len(messages) != len(r["msgs"]):
        raise ValueError("Duplicate message ID")
    received, adopted = set(), set()
    for _, kind, who, mid, _, label, *_ in r["trace"]:
        if kind == "recv" and label == "a":
            received.add((mid, who))
        if kind == "adopt" and mid != -1:
            adopted.add((mid, who))
    if any(mid not in messages for mid, _ in received | adopted):
        raise ValueError("Trace has unknown messages")
    return dict(messages=len(messages),
                distinct_explicit_order_ids=len({m["order"] for m in messages.values()
                                                if m["order"] is not None}),
                addressed_receipt_pairs=len(received),
                distinct_recipients=len({who for _, who in received}),
                message_linked_adoption_pairs=len(adopted),
                linked_receipt_adoption_pairs=len(received & adopted))


def diary():
    with (HERE.parent/"duty/december-1914.csv").open() as f:
        rows = list(csv.DictReader(f))
    counts = Counter(r["transport_observation"] for r in rows)
    if len({r["date"] for r in rows}) != 31 or len(rows) != 31 or set(counts) != {"positive","negative","unknown"}:
        raise ValueError("Review calendar")
    return dict(counts=counts, possible_positive_days=[counts["positive"],31-counts["negative"]])


if __name__ == "__main__":
    traces = []
    for path in map(Path, sys.argv[1:]):
        data = path.read_bytes()
        record = json.loads(data)
        traces.append(dict(scenario=record["meta"]["scenario"], seconds=record["duration"],
                           sha256=hashlib.sha256(data).hexdigest(), **communication(record)))
    print(json.dumps(dict(historical_calendar=diary(), simulated_traces=traces), indent=2))
