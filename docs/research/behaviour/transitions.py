"""Offline discrete-time competing transitions. One process and clock per table.

A spell enters a state at offset zero. Each tick is one completed observation
interval. Only a fully observed interval can supply a stay. The process definition
fixes the subject (person, group, message or organization) and the event vocabulary.
"""
from collections import Counter, defaultdict
from dataclasses import dataclass
from math import isfinite


@dataclass(frozen=True)
class Spell:
    family: str
    context: str
    subject: str
    episode: str
    intervals: int
    # None means still in the starting state when follow-up ends.
    event: str | None


def estimate(spells, events, *, held_out=()):
    """Return counts by context and time since entry. Use only complete risk sets."""
    if not events or "stay" in events or None in events or len(set(events)) != len(events):
        raise ValueError("Invalid transition vocabulary")
    unique = set()
    groups = defaultdict(list)
    held_out = set(held_out)
    for s in spells:
        if s.family in held_out:
            continue
        if not all((s.family, s.subject, s.episode, s.context)):
            raise ValueError("Missing cluster, subject, episode or context")
        key = s.family, s.subject, s.episode
        if key in unique:
            raise ValueError(f"Duplicate spell {key}")
        unique.add(key)
        if (s.event is not None and s.event not in events) or type(s.intervals) is not int:
            raise ValueError("Unknown transition or imprecise clock")
        if s.intervals < 0 or (s.event is not None and s.intervals == 0):
            raise ValueError("An event requires an observed interval")
        if s.intervals:
            groups[s.context].append(s)
    out = {}
    for context, members in groups.items():
        exits = Counter((s.intervals, s.event) for s in members)
        last = Counter(s.intervals for s in members)
        n = len(members)
        rows = []
        for age in range(1, max(last)+1):
            row = {e: exits[age, e] for e in events}
            row["stay"] = n - sum(row.values())
            rows.append(row)
            n -= last[age]
        out[context] = rows
    return out


def predict(counts, context, *, parent_weight=0.):
    """Blend with the other training contexts at the same elapsed time.

    parent_weight is an explicit effective sample size, not fitted on the test
    family. Do not extrapolate after the target has no remaining observations.
    """
    if not isfinite(parent_weight) or parent_weight < 0:
        raise ValueError("Invalid pooling weight")
    if context not in counts:
        raise ValueError("Unobserved context")
    rows = counts[context]
    cumulative = {k: 0. for k in rows[0] if k != "stay"}
    survival = 1.
    for age, observed in enumerate(rows):
        other = Counter()
        if parent_weight:
            for name, series in counts.items():
                if name != context and len(series) > age:
                    other.update(series[age])
        n, m = sum(observed.values()), sum(other.values())
        w = parent_weight if m else 0.
        p = {k: (v + w*other[k]/max(m,1))/(n+w) for k, v in observed.items()}
        for k in cumulative:
            cumulative[k] += survival*p[k]
        survival *= p["stay"]
        yield dict(interval=age+1, at_risk=n, conditional=p,
                   cumulative=cumulative.copy(), remaining=survival)
