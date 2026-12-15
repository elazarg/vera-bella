"""Audit all battalion observer ledgers, save descriptive results and build an offline replay."""
import argparse
import csv
import json
import subprocess
import tempfile
from bisect import bisect_right
from collections import Counter
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent
MODES = ('normal', 'messengers', 'no-dispatch', 'half-fleet', 'detailed')
STAGES = ('waiting', 'collecting', 'at_station', 'processing', 'awaiting_ride',
          'aboard', 'at_clearing', 'clearing', 'complete')


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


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
    work = [0] * len(cases)
    watches = {}
    trucks = 0
    staff_seconds = 0
    for d in r['duties']:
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
        if role == 'Ambulance':
            check(1 <= len(d['cases']) <= 4, 'manifest size')
        for case_id in d['cases']:
            k = work[case_id]
            case = cases[case_id]
            check(role == ('Bearer', 'Intake', 'Ambulance', 'Clear')[k], 'wrong case custodian')
            check(crew['home'] == (case['company'] if k < 3 else 3), 'wrong office')
            stamps = case['times']
            check(stamps[2*k+1] == start, 'wrong case assignment')
            transfer = end if k == 0 else turn
            check(stamps[2*k+2:2*k+3] == ([transfer] if transfer <= close else []), 'handover')
            work[case_id] += 1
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


def study(lines, out):
    rows, examples, builds = [], {}, set()
    for line in lines:
        r = json.loads(line)
        variant, seed = r['variant'], r['seed']
        check((seed, variant) == (1 + len(rows)//len(MODES), MODES[len(rows) % len(MODES)]),
              'runs missing or in wrong order')
        builds.add(r['build'])
        jobs = [(c['company'], c['times'][0]) for c in r['cases']]
        if variant == MODES[0]:
            reference = jobs
        check(jobs == reference, 'unpaired workload')
        try:
            rows.append(audit(r))
        except ValueError as exc:
            raise ValueError(f'{seed} {variant} — {exc}') from exc
        if seed == 1:
            examples[variant] = r
    check(len(rows) == 32 * len(MODES) and len(builds) == 1, 'incomplete or mixed builds')
    out.mkdir(exist_ok=True, parents=True)
    with (out / 'results.csv').open('w', newline='') as f:
        writer = csv.DictWriter(f, rows[0].keys(), lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    print(builds.pop())
    paired = {v: [row for row in rows if row['variant'] == v] for v in MODES}
    for v, group in paired.items():
        base = paired['messengers' if v == 'detailed' else 'normal']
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
    source.add_argument('--input', type=Path, help='saved rb battalion --compare output')
    source.add_argument('--rb', default='target/release/rb')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if args.input:
        with args.input.open() as f:
            study(f, args.out)
    else:
        with tempfile.TemporaryFile(mode='w+t') as f:
            subprocess.run([args.rb, 'battalion', '--compare'], stdout=f, check=True)
            f.seek(0)
            study(f, args.out)


if __name__ == '__main__':
    main()
