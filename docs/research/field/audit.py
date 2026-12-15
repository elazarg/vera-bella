"""Reconstruct field service from the exported roster, stops and duty intervals."""
from collections import Counter, defaultdict
from math import ceil, dist

CLOSE = 7200
RELIEF = 3600
MOBILE = {"Aid", "Bearer", "Ambulance", "Shuttle", "Truck"}
MOTOR = {"Ambulance", "Shuttle", "Truck"}


def roster(p):
    f = p["field"]
    assert [p["close"], p["relief"], p["step"], p["load"]] == [CLOSE, RELIEF, 10, 16]
    assert p["initial"] == [24, 24, 24, 48, 640]
    assert (f["ticks"], f["tick_s"]) == ((14400, .5) if f["detail"] == "Entity" else (720, 10))
    crews, people, units = p["crews"], p["people"], p["units"]
    assert len(people) == 516 and len(crews) == len(f["places"]) == 149
    assert sorted(m for c in crews for m in c["members"]) == list(range(516))
    parents = [None, 0, 1, 1, 1, 0, 5, 5, 5, 0, 9, 9, 9, 0, 13, 13] + [None] * 4
    assert [u["parent"] for u in units] == parents
    assert [u["level"] for u in units] == [
        "Battalion" if i == 0 else "Company" if v == 0 else "Platoon"
        for i, v in enumerate(parents)]
    assert Counter(c["role"] for c in crews) == dict(
        Watch=10, Runner=8, Truck=5, Bearer=30, Intake=18, Ambulance=30,
        Clear=20, Aid=18, Shuttle=10)
    offices = [1, 5, 9, 13, 0]
    counts, seats = Counter(), []
    for c, place in zip(crews, f["places"]):
        if c["role"] in MOTOR:
            assert place["seats"] == c["members"]
            seats.append(place["vehicle"])
        else:
            assert not place["seats"] and place["vehicle"] is None
        for m in c["members"]:
            u = people[m]["unit"]
            assert (people[m]["kj"] > 0) == (f["detail"] == "Entity")
            if c["role"] in ("Aid", "Shuttle"):
                assert m >= 460 and u == 16 + c["home"]
            else:
                head = offices[c["home"]]
                assert m < 460 and (u == head or (head != 0 and parents[u] == head))
                counts[head] += 1
    assert sorted(seats) == list(range(45))
    assert [counts[i] for i in offices] == [102, 102, 102, 112, 42]
    assert len(f["watches"]) == 2
    assert sorted(i for watch in f["watches"] for i in watch) == [
        i for i, c in enumerate(crews) if c["role"] == "Watch"]
    for watch in f["watches"]:
        assert [crews[i]["home"] for i in watch] == list(range(5))


def travel(d, legs, role, pos, base, dest, detail):
    """Every leg is contiguous. Only an aid party can stand waiting at a pickup."""
    transfer = d["transferTo"] is not None
    assert 1 <= len(legs) <= (3 if transfer else 2)
    t = d["start"]
    for j, l in enumerate(legs):
        points, stop = l["points"], l["stop"]
        assert l["start"] == t and points[0] == pos
        if transfer:
            x = base[0] if j == 0 else dest[0]
            assert l["to"] == [x, 585 if j < 2 else 610]
        else:
            assert l["to"] == (dest if j == 0 else base)
        assert all(dist(a, b) <= 20.02 for a, b in zip(points, points[1:]))
        pos = points[-1]
        if stop is None:
            assert j == len(legs) - 1 and d["end"] is None
            assert len(points) == 1 + (CLOSE - t) // 10
            if j == 0 or transfer:
                assert d["turn"] is None
            return pos
        assert t < stop <= CLOSE
        if detail == "Entity":
            assert stop * 2 == int(stop * 2)
        else:
            speed = 2 if role in MOTOR else 1.35
            assert abs(stop - t - dist(points[0], l["to"]) / speed) < .01
        arrival = ceil(stop / 10) * 10
        assert len(points) == 1 + (arrival - t) // 10
        assert dist(pos, l["to"]) <= 2.01
        t = arrival
        if j == 0 and not transfer:
            if role == "Aid":
                if d["turn"] is None:
                    assert len(legs) == 1 and d["end"] is None
                    return pos
                assert t <= d["turn"]
                t = d["turn"]
            assert t == d["turn"]
    assert len(legs) == (3 if transfer else 2) and d["end"] == t
    if transfer:
        assert d["turn"] == t
    return pos


def check_requests(p):
    """Reconstruct requests from the chronological slips, including lost replies.

    In these radio-only runs the report cadence (60 s) exceeds both
    transmission steps together. A request is resolved before the next slip.
    The lender knows on acceptance, HQ knows on receipt of a later slip.
    """
    loan = p.get("loan")
    assert (loan is not None) == (p["field"]["case"] == "loan")
    if loan is not None:
        assert (loan["from"], loan["to"], loan["travel"]) == (2, 0, 480)
    accepted, confirmed = None, False
    expected = []
    for i, r in enumerate(p["reports"]):
        lender = r["company"] == 2
        promise = lender and accepted is not None and accepted <= r["at"]
        assert r["promised"] is promise, ("promise", i)
        if loan is None or not r["accepted"]:
            continue
        if lender:
            confirmed = promise
        sent = r["arrived"]
        if (r["company"] != 0 or r["awaitingRide"] < 4 or confirmed
                or sent + 10 + 480 >= RELIEF):
            continue
        # Delivery is observed separately. Its possibility, identity and
        # timing are constrained even when the first request went unheard.
        n = len(expected)
        assert n < len(loan["requests"]), ("missing request", i)
        arrived = loan["requests"][n]["arrived"]
        assert arrived in (None, sent + 10)
        expected.append(dict(paper=i, sent=sent, arrived=arrived))
        if accepted is None:
            accepted = arrived
    if loan is not None:
        assert loan["requests"] == expected, "request history"
        assert loan["accepted"] == accepted, "first acceptance"


def assignments(p, layout):
    f, crews = p["field"], p["crews"]
    relay = f["case"] in ("relay", "no-dispatch")
    legs = defaultdict(list)
    for l in f["legs"]:
        legs[l["duty"]].append(l)
    home = [place["start"] for place in f["places"]]
    base, pos = home.copy(), home.copy()
    offices = [c["home"] for c in crews]
    free = [0] * len(crews)
    work = [dict() for _ in p["cases"]]
    shifts = set()
    enabled = set()
    for origin in range(3):
        eligible = [i for i, c in enumerate(crews) if c["home"] == origin and c["role"] == "Ambulance"]
        enabled.update(eligible[:5])
    transfers = []
    for i, d in enumerate(p["duties"]):
        c, ids, office = d["crew"], d["cases"], d["office"]
        role = crews[c]["role"]
        start, turn, end = d["start"], d["turn"], d["end"]
        assert office == offices[c] and free[c] <= start < CLOSE
        assert start < (turn or 99999) <= (end or 99999)
        assert all(v is None or v % 10 == 0 for v in (start, turn, end))
        free[c] = end or CLOSE
        assert (d["paper"] is not None) == (role == "Truck")
        if d["transferTo"] is not None:
            assert role == "Ambulance" and not ids and p["loan"]["crew"] == c
            dest = home[c] if d["transferTo"] == 2 else [765 if layout == "compact" else 700, 610]
            transfers.append(d)
        elif role == "Watch":
            assert not ids and start in (0, RELIEF) and end == turn == start + RELIEF
            assert c == f["watches"][start // RELIEF][office]
            shifts.add(c)
        elif role in ("Intake", "Clear"):
            assert len(ids) == 1 and turn == end == start + (120 if role == "Intake" else 240)
        elif role == "Truck":
            assert not ids and f["case"] != "no-dispatch"
            to = p["reports"][d["paper"]]["company"]
            dest = ([base[c][0], 1600] if to == 3 else
                    [home[f["watches"][0][to]][0], base[c][1]])
        elif role in ("Aid", "Bearer"):
            assert len(ids) == 1
            party = c if role == "Aid" else work[ids[0]]["Aid"]["crew"]
            dest = [home[party][0], 500 if role == "Aid" else 503]
        else:
            assert role in ("Shuttle", "Ambulance") and 1 <= len(ids) <= 4
            assert relay or role != "Shuttle"
            dest = [base[c][0], 920 if role == "Ambulance" and relay else 1600]
        if role == "Ambulance":
            assert c in enabled
        for case in ids:
            assert 0 <= case < len(work) and role not in work[case]
            assert office == (3 if role in ("Shuttle", "Clear") else p["cases"][case]["company"])
            work[case][role] = d
        if role in MOBILE:
            track = legs.pop(i)
            pos[c] = travel(d, track, role, pos[c], base[c], dest, f["detail"])
            if role in ("Aid", "Bearer", "Ambulance", "Shuttle"):
                for case in ids:
                    work[case][role + "_bay"] = track[0]
            if d["transferTo"] is not None and end is not None:
                offices[c], base[c] = d["transferTo"], dest
    assert not legs and len(shifts) == 10
    if f["case"] == "loan":
        loan = p["loan"]
        out, back = transfers
        assert loan["accepted"] == out["start"] and out["end"] < RELIEF <= back["start"]
        assert [out["office"], out["transferTo"], back["office"], back["transferTo"]] == [2, 0, 0, 2]
        assert back["end"] <= CLOSE
    else:
        assert not transfers and "loan" not in p
    return work


def manifest(case, w, relay):
    ts = case["times"]
    assert 1 <= len(ts) <= 9 and ts == sorted(ts) and ts[-1] <= CLOSE
    assert all(t % 10 == 0 for t in ts)
    # Fixed service reservations can extend past closing. No future stamp
    # can appear on a case and no planned arrival can satisfy a handover.
    def stamp(i, time):
        expected = time if time is not None and time <= CLOSE else None
        assert (ts[i] if len(ts) > i else None) == expected
    for role, start in (("Bearer", 1), ("Intake", 3), ("Ambulance", 5), ("Clear", 7)):
        assert (role in w) == (len(ts) > start)
        if role not in w:
            continue
        d = w[role]
        stamp(start, d["start"])
        if role == "Ambulance" and relay:
            shuttle = w.get("Shuttle")
            if shuttle:
                assert d["turn"] is not None and d["turn"] <= shuttle["start"]
                assert d["cases"] == shuttle["cases"]
            stamp(6, shuttle and shuttle["turn"])
        else:
            stamp(start + 1, d["end"] if role == "Bearer" else d["turn"])
    if "Aid" in w:
        assert ts[0] <= w["Aid"]["start"]
        assert w["Aid"]["turn"] == w.get("Bearer", {}).get("turn")
    if "Bearer" in w:
        aid = w["Aid_bay"]
        assert aid["stop"] is not None and aid["stop"] <= ts[1]
        if w["Bearer"]["turn"] is not None:
            assert dist(aid["points"][-1], w["Bearer_bay"]["points"][-1]) <= 6
    if "Shuttle" in w:
        assert relay and "Ambulance" in w


def account(p):
    """Rebuild each snapshot, then independently choose a consignment from received slips."""
    papers, crews, f = p["reports"], p["crews"], p["field"]
    assert len(papers) == 120 and len(p["frames"]) == 121
    booked = Counter()
    roles = Counter()
    stages = Counter()
    sent, received = [0] * 4, [0] * 4
    desk = [None] * 4
    stock = p["initial"].copy()
    road = simultaneous = 0
    starts, ends, drops, arrivals, progress = (defaultdict(list) for _ in range(5))
    for case in p["cases"]:
        for index, t in enumerate(case["times"]):
            progress[t].append((index, case["company"]))
    for i, r in enumerate(papers):
        assert r["at"] == i * 60 and r["company"] == i % 4
        assert r["channel"] == "radio" and r["runner"] is None
        assert r["arrived"] in (None, r["at"] + 10)
        assert r["accepted"] == (r["arrived"] is not None)
        if r["accepted"]:
            arrivals[r["arrived"]].append(i)
    for d in p["duties"]:
        starts[d["start"]].append(d)
        ends[d["end"]].append(d)
        if d["paper"] is not None:
            drops[d["turn"]].append(papers[d["paper"]]["company"])
    for t in range(0, CLOSE + 1, 10):
        for i in arrivals[t]:
            desk[papers[i]["company"]] = i
        for k, o in progress[t]:
            if k:
                stages[k - 1, o] -= 1
                assert stages[k - 1, o] >= 0
            stages[k, o] += 1
        for dest in drops[t]:
            received[dest] += 16
            stock[dest] += 16
            road -= 16
        for d in ends[t]:
            roles[crews[d["crew"]]["role"]] -= 1
            booked[d["crew"]] -= 1
        truck = None
        for d in starts[t]:
            c = d["crew"]
            role = crews[c]["role"]
            roles[role] += 1
            booked[c] += 1
            if role in ("Intake", "Clear"):
                stock[d["office"]] -= 1
            if role == "Truck":
                assert t % 60 == 0 and truck is None
                truck = d["paper"]
        assert min(stock) >= 0 and road >= 0
        if t % 60:
            continue
        watch = f["watches"][int(t >= RELIEF)]
        if t < CLOSE:
            r = papers[t // 60]
            o = r["company"]
            assert r["author"] == crews[watch[o]]["members"][0]
            assert (r["stock"], r["received"]) == (stock[o], received[o])
            assert r["waiting"] == (stages[2, o] if o < 3 else sum(stages[6, a] for a in range(3)))
            assert r["awaitingRide"] == stages[4, o]
            # Decision point. Reconstruct availability *before* the new departure.
            needs = []
            if f["case"] != "no-dispatch" and stock[4] >= 16 and roles["Truck"] - int(truck is not None) < 5:
                for dest, i in enumerate(desk):
                    if i is None:
                        continue
                    slip = papers[i]
                    outstanding = sent[dest] - slip["received"]
                    assert outstanding >= 0
                    need = (32 if dest == 3 else 16) + slip["waiting"] - slip["stock"] - outstanding
                    if need > 0:
                        needs.append((need, -slip["at"], i))
            assert truck == (max(needs)[2] if needs else None)
            if truck is not None:
                sent[papers[truck]["company"]] += 16
                stock[4] -= 16
                road += 16
        counts = [sum(stages[k, o] for o in range(3)) for k in range(9)]
        assert sum(stock) + road + sum(counts[3:]) + sum(counts[7:]) == sum(p["initial"])
        headcount = sum(len(crews[c]["members"]) * n for c, n in booked.items())
        assert p["frames"][t // 60] == dict(
            at=t, stock=stock, road=road, stages=counts, papers=desk,
            onDuty=headcount, officer=crews[watch[4]]["members"][0])
        if all(roles[x] for x in ("Aid", "Bearer", "Intake", "Truck", "Ambulance", "Clear", "Watch")):
            if f["case"] != "relay" or roles["Shuttle"]:
                simultaneous += 1
    return simultaneous


def audit(p, layout):
    if not __debug__:
        raise RuntimeError("Assertions are required. Remove -O or PYTHONOPTIMIZE.")
    roster(p)
    check_requests(p)
    work = assignments(p, layout)
    for case, w in zip(p["cases"], work):
        manifest(case, w, p["field"]["case"] in ("relay", "no-dispatch"))
    return work, account(p)
