"""Reconstruct the ten displayed decisions independently from the recorded inputs."""
from functools import cache

MASK = 2**64 - 1


def mix(z):
    z = (z + 0x9E3779B97F4A7C15) & MASK
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
    return z ^ (z >> 31)


@cache
def draws(*tags):
    # Match rb_core::rng for the published sample only, seed 1 and unit 0.
    key = mix(mix(1))
    for tag in tags:
        key = mix(key ^ ((tag * 0xD6E8FEB86659FD93) & MASK))
    return tuple((mix(key ^ mix(i)) >> 11) / 2**53 for i in range(1, 21))


def bit(mask, i):
    return (mask >> (i % 10)) & 1


def check_decisions(r, size, split):
    """Return a mask of decisions changed by access to earlier updates this interval."""
    assert r["seed"] == 1
    slots = r.get("slots", [0]*10)
    if "slots" in r:
        assert slots == [int(5*x) for x in draws(MASK)[:10]]
    de, ru = split[0][0], split[1][0]
    effects = []
    for k, (before, msg, heard, old, used, after) in enumerate(r["sample"]):
        t = 240 + k*5
        if t < 330:
            assert (before, msg, heard, old, used, after) == (0, -1, 0, -1, 0, 0)
            effects.append(0)
            continue
        frame = r["frames"][k]
        a = size*de - sum(frame[:de])
        b = size*ru - sum(frame[105:105+ru])
        rate = 0.18*b/max(a+b, 1)
        replay, frozen = 0, 0
        for i in sorted(range(10), key=slots.__getitem__):
            if t > 330 and r["channel"] in ("Reports", "Confirmed", "Memory"):
                assert bit(heard, i) == (draws(t-5)[2*i+1] < .75)
            if r["channel"] == "Memory":
                prior_receipt = bit(r["sample"][k-1][2], i)
                assert bit(used, i) == (prior_receipt and draws(t, 1)[i] < .75)
            private = .75 if bit(before, i) else rate
            p = private
            if bit(heard, i):
                p += .12*(msg-private)
            if bit(used, i):
                p += .12*(old-private)
            frozen_p = p
            if r["channel"] != "Private":
                for j in ((i-1) % 10, (i+1) % 10):
                    snapshot = replay if slots[j] < slots[i] else before
                    p += .125*(bit(snapshot, j)-private)
                    frozen_p += .125*(bit(before, j)-private)
            u = draws(t)[2*i]
            replay |= (u < p) << i
            frozen |= (u < frozen_p) << i
        assert replay == after, (size, r["channel"], t, replay, after)
        effects.append(replay ^ frozen)
    return effects
