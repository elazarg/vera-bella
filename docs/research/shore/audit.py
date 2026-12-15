"""Check the shore book from messages and the physical account from individual times."""
from collections import defaultdict, deque
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
INPUT = tomllib.loads((HERE.parents[2] / 'data/support/malo-1940.toml').read_text())
MODES = ('direct', 'continuous', 'register', 'recheck')
TEAMS, RELIEF, DELAY = 2, 10800, [15, 90]
SEATS, END, PEOPLE = (INPUT[k] for k in ('seats', 'duration_s', 'people'))


def check(condition, msg):
    if not condition:
        raise ValueError(msg)


def within(t, bounds):
    return bounds[0] <= t <= bounds[1]


def officer(r, t):
    return int(t >= RELIEF and r['mode'] in ('register', 'recheck'))


def calls(r):
    return sorted(((b['call'], b) for b in r['boats'] if b['call']),
                  key=lambda pair: pair[0]['load'])


def office(r):
    """Replay only arrivals visible from shore, delivered slips and the local queue."""
    arrivals, receipts, orders = defaultdict(list), defaultdict(list), defaultdict(list)
    slips = r['slips']
    for i, b in enumerate(r['boats']):
        if b['beach'] is not None:
            arrivals[b['beach']].append((b['boat'], i))
        if c := b['call']:
            orders[c['at']].append((c['load'], i))
    for i, s in enumerate(slips):
        t = s['arrived']
        direct = r['mode'] == 'direct' or s['sent'] == 0
        if t is None:
            check(s['reader'] is None and not s['accepted'] and not direct and
                  s['sent'] + DELAY[1] > END, 'missing receipt')
            continue
        check(t <= END and within(t-s['sent'], [0, 0] if direct else DELAY), 'delivery time')
        check(s['reader'] == officer(r, t), 'wrong recipient')
        receipts[t].append(i)

    issued = [0]*TEAMS
    ready = [None]*TEAMS
    line = deque()
    load = 0
    for t in sorted(arrivals.keys() | receipts.keys() | orders.keys() | {RELIEF}):
        if t == RELIEF and r['mode'] == 'recheck':
            ready = [None]*TEAMS
        for i in receipts[t]:
            s = slips[i]
            k = s['team']
            old = ready[k]
            accept = issued[k] == s['serial'] and (old is None or slips[old]['sent'] < s['sent'])
            check(s['accepted'] == accept, 'stale or missing clearance')
            if accept:
                ready[k] = i
        line.extend(i for _, i in sorted(arrivals[t]))
        for n, i in sorted(orders[t]):
            check(n == load and line and line.popleft() == i, 'boat skipped queue')
            c = r['boats'][i]['call']
            k = next((k for k, paper in enumerate(ready) if paper is not None), None)
            check(k is not None and (c['team'], c['paper']) == (k, ready[k]), 'unauthorized call')
            ready[k] = None
            issued[k] += 1
            check(c['serial'] == issued[k] and c['officer'] == officer(r, t), 'wrong signature')
            load += 1
        check(not line or all(i is None for i in ready), 'missed dispatch')


def physical(r):
    """Rebuild individual custody, team occupancy and the berth without the office book."""
    check((r['people'], r['end']) == (PEOPLE, END), 'workload')
    observed = lambda t: t if t <= END else None
    launches = {(i, 0): 0 for i in range(INPUT['boats'])}
    work, queue, shore, boarded = {}, 0, PEOPLE*END, 0
    for b in r['boats']:
        key = b['boat'], b['number']
        check(key not in work, 'duplicate trip')
        work[key] = b['launch']
        outward, draws, back, exchange = b['inputs']
        check(len(draws) == SEATS and within(outward, INPUT['leg_s']) and
              within(back, INPUT['leg_s']) and within(exchange, INPUT['handoff_s']), 'trip inputs')
        check(b['beach'] == observed(b['launch'] + outward), 'arrival')
        if b['beach'] is not None:
            queue += (b['call']['at'] if b['call'] else END) - b['beach']

    releases = [(k, 0, 0, False) for k in range(TEAMS)]
    busy = [0]*TEAMS
    at_relief = [(0, 0)]*TEAMS
    returning = []
    for c, b in calls(r):
        k, now = c['team'], c['at']
        check(b['beach'] is not None and b['beach'] <= now <= END, 'boarding window')
        check(0 <= k < TEAMS and busy[k] <= now, 'overlapping team duty')
        _, draws, back, _ = b['inputs']
        times = []
        for delay, service in draws:
            check(within(delay, INPUT['ready_s']) and within(service, INPUT['board_s']), 'seat inputs')
            now = max(now, b['beach']+delay) + service
            if now <= END:
                times.append(now)
                shore -= END-now
                boarded += 1
        check(times == c['boarded'], 'passenger times')
        busy[k] = now
        if c['at'] < RELIEF:
            at_relief[k] = (now, c['serial'])
        if now <= END:
            releases.append((k, c['serial'], now, False))
        check(c['alongside'] == observed(now+back), 'crossing')
        if c['alongside'] is not None:
            returning.append((c['alongside'], b['boat'], b, c))
        else:
            check(c['start'] is None and c['handoff'] is None, 'early transfer')
    releases.extend((k, n, RELIEF, True) for k, (until, n) in enumerate(at_relief) if until <= RELIEF)
    check(sorted(releases) == sorted((s['team'], s['serial'], s['sent'], s['poll'])
                                    for s in r['slips']), 'missing or invented release')

    received = delivered = free = wait = voyages = 0
    for at, boat, b, c in sorted(returning, key=lambda row: row[:2]):
        start = max(free, at)
        wait += min(start, END)-at
        free = start + b['inputs'][3]
        check((c['start'], c['handoff']) == (observed(start), observed(free)), 'berth conflict')
        if free > END:
            continue
        received += SEATS
        if free < END and len(launches)*SEATS < PEOPLE:
            launches[boat, b['number']+1] = free
        if received-delivered == INPUT['transfer_limit'] or received == PEOPLE:
            check(voyages < len(r['offshore']), 'missing voyage')
            depart, drop, back = r['offshore'][voyages]
            voyages += 1
            check(depart == free, 'offshore departure')
            # Even a censored crossing must admit at least one legal duration.
            lo, hi = INPUT['offshore_s']
            check(any((observed(free+n//2), observed(free+n)) == (drop, back)
                      for n in range(lo, hi+1)), 'offshore clock')
            if drop is not None:
                delivered = received
            free = back if back is not None else END+1
    check(voyages == len(r['offshore']) and launches == work, 'boat reuse or voyage count')
    check(r['counts'] == [PEOPLE-boarded, boarded-received, received-delivered, delivered],
          'passenger custody')
    check([r['queue_boat_s'], r['shore_person_s'], r['berth_boat_s']] == [queue, shore, wait],
          'incorrect waits')


def audit(data):
    check((data['schema'], data['teams'], data['relief'], data['delay']) ==
          ('shore-1', TEAMS, RELIEF, DELAY), 'unexpected exercise')
    rows = data['runs']
    check([(r['seed'], r['mode']) for r in rows] ==
          [(n, m) for n in range(1, 65) for m in MODES], 'missing or repeated runs')
    for seed in range(64):
        group = rows[4*seed:4*seed+4]
        inputs, delays, trips = {}, {}, {}
        for r in group:
            try:
                physical(r)
                office(r)
                for b in r['boats']:
                    key = b['boat'], b['number']
                    check(inputs.setdefault(key, b['inputs']) == b['inputs'], 'unpaired inputs')
                for i, (start, drop, back) in enumerate(r['offshore']):
                    if back is not None:
                        check(trips.setdefault(i, back-start) == back-start, 'unpaired voyage')
                for p in r['slips']:
                    if r['mode'] != 'direct' and p['arrived'] is not None:
                        key = p['team'], p['serial'], p['poll']
                        delay = p['arrived']-p['sent']
                        check(delays.setdefault(key, delay) == delay, 'unpaired report')
            except ValueError as e:
                raise ValueError(f"{r['seed']} {r['mode']} — {e}") from e
        a, b = group[1:3]
        # All differences in the continuous/register control must be in signatures alone.
        def unsigned(r):
            return dict(r, mode=None, slips=[dict(s, reader=None) for s in r['slips']],
                        boats=[dict(v, call=dict(v['call'], officer=None) if v['call'] else None)
                               for v in r['boats']])
        check(unsigned(a) == unsigned(b), 'register changed the history')
        before = lambda r: [(c, v['boat']) for c, v in calls(r) if c['at'] < RELIEF]
        check(before(b) == before(group[3]), 'early response to relief')
    return rows
