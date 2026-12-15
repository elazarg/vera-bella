"""Audit all battalion observer ledgers, save descriptive results and build an offline replay."""
import argparse
import csv
import json
import subprocess
import tempfile
from bisect import bisect_right
from collections import Counter
from itertools import groupby
from math import dist
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent
MODES = ('normal', 'messengers', 'no-dispatch', 'half-fleet', 'detailed')
LOANS = {'loan': 'normal', 'half-loan': 'half-fleet'}
STAGES = ('waiting', 'collecting', 'at_station', 'processing', 'awaiting_ride',
          'aboard', 'at_clearing', 'clearing', 'complete')


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def audit_journey(r):
    """Match the one physical track to the duty book before using any measured times."""
    j = r['journey']
    crew = r['loan']['crew']
    if crew is None:
        check(j is None, 'movement without a loan')
        return set()
    check(j is not None and j['crew'] == crew, 'wrong moving crew')
    source, target = r['loan']['from'], r['loan']['to']
    check(j['speed_mps'] == 2 and r['step'] == 10, 'changed exercise assumptions')
    sites = j['sites']
    check(sites == [[400, 550], [850, 400], [1400, 500], [1120, 1300]], 'changed sites')
    expected = []
    for index, duty in enumerate(r['duties']):
        if duty['crew'] != crew:
            continue
        to = duty['transferTo']
        if to is not None:
            check(duty['turn'] == duty['end'], 'split transfer')
            expected.append((index, duty['start'], to, duty['end']))
        elif duty['office'] == target:
            expected.extend([(index, duty['start'], 3, duty['turn']),
                             (index, duty['turn'], target, duty['end'])])
    check(expected and expected[0][2] == target and expected[-1][2] == source, 'missing crossing')
    check(len(expected) == len(j['legs']), 'unmatched leg')
    step = r['step']
    points = j['positions']
    check([t for t, x, y in points] == list(range(expected[0][1], expected[-1][3]+1, step)),
          'discontinuous vehicle clock')
    check(points[0][1:] == sites[source], 'wrong departure')
    for a, b in zip(points, points[1:]):
        check(dist(a[1:], b[1:]) <= j['speed_mps'] * step + 0.02, 'vehicle jumped')
    samples = {t: (x, y) for t, x, y in points}
    last = expected[0][1]
    for (index, start, to, end), leg in zip(expected, j['legs']):
        check((leg['duty'], leg['start'], leg['to']) == (index, start, to), 'wrong leg')
        stop = leg['stopped']
        check(stop is not None and last <= start < stop and end-step < stop <= end,
              'handover outside first desk tick after stop')
        check(dist(samples[end], sites[to]) <= 2.01, 'handover away from site')
        check(all(samples[t] == samples[last] for t in range(last, start+1, step)), 'moved off duty')
        last = end
    return {index for index, *_ in expected}


def audit(r):
    cases, reports, crews = r['cases'], r['reports'], r['crews']
    close = r['close']
    check(close == 7200 and len(r['people']) == 460, 'shift or strength changed')
    check([f['at'] for f in r['frames']] == list(range(0, close + 1, 60)), 'missing minute')
    check(sorted(i for c in crews for i in c['members']) == list(range(460)), 'crew membership')
    check(len(reports) == 120, 'missing company account')
    # Each person must be in a unit that reports to this same headquarters.
    levels = r['units']
    check([u['level'] for u in levels if u['parent'] is None] == ['Battalion'], 'root')
    companies = [i for i, u in enumerate(levels) if u['level'] == 'Company']
    check(len(companies) == 4 and all(levels[i]['parent'] == 0 for i in companies), 'companies')
    for crew in crews:
        for member in crew['members']:
            unit = r['people'][member]['unit']
            if levels[unit]['level'] == 'Platoon':
                unit = levels[unit]['parent']
            check(unit == (companies + [0])[crew['home']], 'crew assigned to wrong unit')
    check(r['frames'][59]['officer'] != r['frames'][60]['officer'], 'no relief')
    # Reconstruct movements of kits and staff from the duty book, independently
    # of the engine's stock counters. A prearranged return can be after close.
    delta = [[0] * 7 for _ in r['frames']]
    arrived = [[] for _ in range(4)]
    free = [0] * len(crews)
    office = [c['home'] for c in crews]
    fleet = {i for home in range(3) for i in ambulances(r, home)}
    check(('loan' in r) == (r['variant'] in LOANS), 'missing or unexpected loan details')
    work = [0] * len(cases)
    watches = {}
    trucks = 0
    staff_seconds = 0
    moving = audit_journey(r) if 'journey' in r else set()
    for index, d in enumerate(r['duties']):
        c, start, turn, end = d['crew'], d['start'], d['turn'], d['end']
        crew = crews[c]
        role = crew['role']
        check(free[c] <= start < close, 'overlapping crew assignments')
        if turn is None:
            check(end is None, 'returned before arrival')
        else:
            check(start < turn <= (end if end is not None else close), 'invalid leg')
        if role == 'Watch':
            slot = (crew['home'], start)
            check(slot not in watches and end == start + r['relief'], 'watch overlap')
            watches[slot] = crew['members'][0]
        check(role == 'Runner' or end is not None, 'unexpected open duty')
        free[c] = end or close + 1
        n = len(crew['members'])
        staff_seconds += n * (min(close, free[c]) - start)
        first = delta[(start + 59) // 60]
        first[6] += n
        if free[c] <= close:
            delta[(free[c] + 59) // 60][6] -= n
        if role == 'Truck':
            trucks += 1
            slip = reports[d['paper']]
            i = slip['company']
            check(slip['accepted'] and slip['arrived'] <= start, 'dispatch without receipt')
            check(r['frames'][start // 60]['papers'][i] == d['paper'], 'old dispatch authority')
            first[4] -= r['load']
            first[5] += r['load']
            if turn <= close:
                then = delta[(turn + 59) // 60]
                then[i] += r['load']
                then[5] -= r['load']
                arrived[i].append(turn)
        if role == 'Runner':
            slip = reports[d['paper']]
            check(slip['runner'] == c and slip['at'] == start, 'wrong messenger')
            check(slip['arrived'] == (turn if turn and turn <= close else None), 'courier timing')
        if role in ('Intake', 'Clear'):
            first[crew['home']] -= 1
        if 'loan' in r:
            check(office[c] == d['office'], 'vehicle left from wrong office')
        dest = d.get('transferTo')
        check(dest is None or role == 'Ambulance', 'ineligible transfer')
        if role == 'Ambulance':
            check(c in fleet, 'unavailable vehicle')
            if dest is not None:
                check(not d['cases'] and d['paper'] is None, 'cargo on a transfer')
                # No subsequent duty can start before this arrival (free[c]).
                office[c] = dest
            else:
                check(1 <= len(d['cases']) <= 4, 'manifest size')
                if index not in moving:
                    leg = (600, 540, 660)[office[c]]
                    check((turn, end) == (start + leg, start + 2*leg), 'wrong ambulance clock')
        for case_id in d['cases']:
            k = work[case_id]
            case = cases[case_id]
            check(role == ('Bearer', 'Intake', 'Ambulance', 'Clear')[k], 'wrong case custodian')
            check(office[c] == (case['company'] if k < 3 else 3), 'wrong office')
            stamps = case['times']
            check(stamps[2*k+1] == start, 'wrong case assignment')
            transfer = end if k == 0 else turn
            check(stamps[2*k+2:2*k+3] == ([transfer] if transfer <= close else []), 'handover')
            work[case_id] += 1
    check(office == [c['home'] for c in crews], 'missing return to original roster')
    for c, count in zip(cases, work):
        times = c['times']
        check(times == sorted(times) and times[-1] <= close and len(times)//2 == count, 'case history')

    ages, missing = [], 0
    account = [*r['initial'], 0, 0]
    for f, changes in zip(r['frames'], delta):
        t = f['at']
        start = 0 if t < r['relief'] else r['relief']
        check(f['officer'] == watches.get((4, start)), 'wrong officer on duty')
        account = [a + b for a, b in zip(account, changes)]
        check(account == [*f['stock'], f['road'], f['onDuty']], 'incorrect staff or stock')
        stages = Counter(bisect_right(c['times'], t) - 1 for c in cases)
        check([stages[i] for i in range(9)] == f['stages'], 'case state')
        for i, paper in enumerate(f['papers']):
            known = [j for j, p in enumerate(reports) if p['company'] == i
                     and p['arrived'] is not None and p['arrived'] <= t]
            check(paper == (known[-1] if known else None), 'desk read missing or obsolete report')
            if paper is None:
                missing += 1
            else:
                ages.append(t - reports[paper]['at'])
    for p in reports:
        t, i = p['at'], p['company']
        start = 0 if t < r['relief'] else r['relief']
        check(p['author'] == watches.get((i, start)), 'wrong reporting officer')
        check(p['arrived'] is None or t < p['arrived'] <= close, 'receipt time')
        check(p['accepted'] == (p['arrived'] is not None), 'unexpected report disposition')
        check(p['stock'] == r['frames'][t//60]['stock'][i], 'stock observed')
        check(p['received'] == r['load'] * sum(at <= t for at in arrived[i]), 'unconfirmed delivery')
        waiting = sum(bisect_right(c['times'], t) == (7 if i == 3 else 3)
                      for c in cases if i == 3 or c['company'] == i)
        check(p['waiting'] == waiting, 'wrong local count')
    delays = [p['arrived'] - p['at'] for p in reports if p['accepted']]
    end = r['frames'][-1]
    return dict(seed=r['seed'], variant=r['variant'], cases=len(cases),
                **dict(zip(STAGES, end['stages'])), reports=len(delays),
                delay_s=round(mean(delays), 2), age_s=round(mean(ages), 2), unknown=missing,
                dispatches=trucks, crew_hours=round(staff_seconds/3600, 2),
                peak_staff=max(f['onDuty'] for f in r['frames']),
                assigned=sum(len(c['members']) for c, until in zip(crews, free) if until),
                **{f'closed_{i}': sum(c['company'] == i and len(c['times']) == 9
                                     for c in cases) for i in range(3)})


def loan_result(control, run):
    """Replay the paper trail and independently account for each office's queue."""
    moving = audit_journey(run) if 'journey' in run else set()
    deal = run['loan']
    source, target = deal['from'], deal['to']
    check((source, target, deal['travel'], run['relief']) == (2, 0, 480, 3600), 'loan terms')
    reports, cases = run['reports'], run['cases']
    check(run['crews'] == control['crews'], 'changed roster')
    check([(p['at'], p['author'], p['arrived']) for p in reports] ==
          [(p['at'], p['author'], p['arrived']) for p in control['reports']], 'unpaired radio')
    requests = deal['requests']
    receipts = [q['arrived'] for q in requests if q['arrived'] is not None]
    commitment = min(receipts, default=None)
    check(deal['accepted'] == commitment, 'missing or invented authority')
    expected = []
    confirmed = None
    for i, p in enumerate(reports):
        at, office = p['at'], p['company']
        waiting = sum(c['company'] == office and bisect_right(c['times'], at) == 5 for c in cases)
        check(waiting == p['awaitingRide'], 'wrong transport queue')
        promised = office == source and commitment is not None and commitment <= at
        check(p['promised'] == promised, 'invented confirmation')
        if not p['accepted']:
            continue
        if promised and confirmed is None:
            confirmed = p['arrived']
        if (confirmed is None and office == target and waiting >= 4
                and p['arrived'] + run['step'] + deal['travel'] < run['relief']):
            expected.append((i, p['arrived']))
    check(expected == [(q['paper'], q['sent']) for q in requests], 'wrong request history')
    check(all(q['arrived'] in (None, q['sent'] + run['step']) for q in requests), 'request time')

    # Track every eligible C vehicle, including those with no duty. Determine
    # the first moment an existing crew could have left, breaking ties by ID.
    eligible = ambulances(run, source)
    moves = [d for d in run['duties'] if d['transferTo'] is not None]
    crew = deal['crew']
    if commitment is None:
        check(crew is None, 'loan without order')
    else:
        ready = dict.fromkeys(eligible, commitment)
        for d in run['duties']:
            if d['crew'] in ready and d['start'] < commitment:
                ready[d['crew']] = max(ready[d['crew']], d['end'])
        leave, first = min((time, c) for c, time in ready.items())
        check(crew == (first if leave + deal['travel'] < run['relief'] else None), 'crew selection')
    check(len(moves) == (0 if crew is None else 2), 'incomplete or duplicate transfer')
    trips = [d for d in run['duties'] if d['crew'] == crew and d['office'] == target and d['cases']]
    if crew is not None:
        outward, back = moves
        check(outward['start'] == leave and outward['end'] < run['relief'], 'departure time')
        check(all(d['start'] < run['relief'] for d in trips), 'extra work after relief')
        recall = max([run['relief']] + [d['end'] for d in trips])
        check(back['start'] == recall, 'premature or delayed recall')
        for d, a, b in ((outward, source, target), (back, target, source)):
            check((d['crew'], d['office'], d['transferTo']) == (crew, a, b), 'wrong vehicle or route')
            if not moving:
                check(d['end'] == d['turn'] == d['start'] + deal['travel'], 'transfer duration')
    row = dict(seed=run['seed'], variant=run['variant'], requests=len(requests),
               received=len(receipts), committed=commitment, confirmed=confirmed, crew=crew,
               cross_s=sum(d['end'] - d['start'] for d in moves), trips=len(trips),
               carried=sum(len(d['cases']) for d in trips),
               returned=moves[1]['end'] if moves else None)
    for shift, label in [(control, 'before'), (run, 'after')]:
        for i, name in enumerate('ABC'):
            group = [c['times'] for c in shift['cases'] if c['company'] == i]
            ready = [times for times in group if len(times) >= 5]
            row[f'{label}_{name}_ready'] = len(ready)
            row[f'{label}_{name}_wait_s'] = sum((t[5] if len(t) > 5 else shift['close']) - t[4] for t in ready)
            row[f'{label}_{name}_finished'] = sum(len(times) == 9 for times in group)
        # A post-run diagnostic. Leave room for kits still in stock or in use.
        frame = shift['frames'][-1]
        loads = sum(d['turn'] <= shift['close'] and shift['reports'][d['paper']]['company'] == 3
                    for d in shift['duties'] if shift['crews'][d['crew']]['role'] == 'Truck')
        row[f'{label}_clearing_loads'] = loads
        row[f'{label}_unused'] = frame['stock'][3]
        row[f'{label}_in_service'] = frame['stages'][7]
        row[f'{label}_finished'] = frame['stages'][8]
        check(shift['initial'][3] + loads * shift['load'] ==
              frame['stock'][3] + sum(frame['stages'][7:]), 'clearing account')
    return row


def ambulances(r, office):
    n = 5 if r['variant'] in ('half-loan', 'half-fleet') else 10
    return [i for i, c in enumerate(r['crews']) if c['role'] == 'Ambulance' and c['home'] == office][:n]


def save(path, rows):
    with path.open('w', newline='') as f:
        writer = csv.DictWriter(f, rows[0].keys(), lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def study(lines, out):
    rows, loans, examples, builds = [], [], {}, set()
    modes = None
    for expected_seed, (seed, group) in enumerate(groupby(map(json.loads, lines), key=lambda r: r['seed']), 1):
        shifts = list(group)
        variants = tuple(r['variant'] for r in shifts)
        if modes is None:
            modes = variants
        check(seed == expected_seed and variants == modes and modes in (MODES, MODES + tuple(LOANS)),
              'runs missing or in wrong order')
        by_name = dict(zip(modes, shifts))
        reference = [(c['company'], c['times'][0]) for c in shifts[0]['cases']]
        for variant, r in by_name.items():
            check('journey' not in r, 'unexpected moving shift in the fixed service comparison')
            builds.add(r['build'])
            check([(c['company'], c['times'][0]) for c in r['cases']] == reference, 'unpaired workload')
            try:
                rows.append(audit(r))
                if variant in LOANS:
                    loans.append(loan_result(by_name[LOANS[variant]], r))
            except ValueError as exc:
                raise ValueError(f'{seed} {variant} — {exc}') from exc
        # Seed 1 was fixed in advance. The first loss and first gain in
        # the half-fleet comparison illustrate the observed spread.
        if seed == 1 or (loans and seed in (7, 19)):
            examples[seed] = by_name
    check(modes and len(rows) == 32 * len(modes) and len(builds) == 1, 'incomplete or mixed builds')
    out.mkdir(exist_ok=True, parents=True)
    save(out / 'results.csv', [r for r in rows if r['variant'] in MODES])
    if loans:
        save(out / 'loans.csv', loans)
    print(builds.pop())
    paired = {v: [row for row in rows if row['variant'] == v] for v in modes}
    for v, group in paired.items():
        base = paired[LOANS.get(v, 'messengers' if v == 'detailed' else 'normal')]
        diff = [a['complete'] - b['complete'] for a, b in zip(group, base)]
        print(v, 'lower/tied/higher', sum(d < 0 for d in diff), diff.count(0),
              sum(d > 0 for d in diff), 'range', min(diff), max(diff))
        print({k: round(mean(r[k] for r in group), 2) for k in rows[0] if k not in ('seed', 'variant')})
    template = (HERE / 'template.html').read_text()
    data = json.dumps(dict(examples=examples, results=rows), separators=(',', ':')).replace('<', r'\u003c')
    (out / 'report.html').write_text(template.replace('/*LEDGERS*/', data))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group()
    source.add_argument('--input', type=Path, help='saved rb battalion --compare output, with or without --loans')
    source.add_argument('--rb', default='target/release/rb')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if args.input:
        with args.input.open() as f:
            study(f, args.out)
    else:
        with tempfile.TemporaryFile(mode='w+t') as f:
            subprocess.run([args.rb, 'battalion', '--compare', '--loans'], stdout=f, check=True)
            f.seek(0)
            study(f, args.out)


if __name__ == '__main__':
    main()
