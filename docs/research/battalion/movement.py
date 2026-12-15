"""Compare a single loan to the same shift with physical vehicle travel."""
import argparse
import json
from pathlib import Path
import subprocess

from study import HERE, STAGES, audit, check, loan_result

SITES = ['A', 'B', 'C', 'Clearing']


def legs(r):
    loan = r['loan']
    for i, d in enumerate(r['duties']):
        if d['crew'] != loan['crew']:
            continue
        to = d['transferTo']
        if to is not None:
            yield (i, d['office'], to, d['start'], d['end'], [])
        elif d['office'] == loan['to']:
            yield (i, d['office'], 3, d['start'], d['turn'], d['cases'])
            yield (i, 3, d['office'], d['turn'], d['end'], [])


def compare(control, service, moving):
    runs = [control, service, moving]
    check([r['variant'] for r in runs] == ['half-fleet', 'half-loan', 'half-loan'], 'wrong conditions')
    check(all(r['build'] == service['build'] and r['seed'] == 1 for r in runs), 'unpaired shifts')
    check('journey' not in service and moving.get('journey'), 'missing movement comparison')
    for r in runs:
        audit(r)
        check([(c['times'][0], c['company']) for c in r['cases']] ==
              [(c['times'][0], c['company']) for c in control['cases']], 'unpaired arrivals')
    a, b = [loan_result(control, r) for r in runs[1:]]
    check(service['loan'] == moving['loan'] and a['confirmed'] == b['confirmed'], 'authority changed')
    check([f['officer'] for f in service['frames']] == [f['officer'] for f in moving['frames']],
          'different relief')
    loan = moving['loan']
    journey = moving['journey']
    request, = loan['requests']
    paper = moving['reports'][request['paper']]
    trips = []
    for baseline, actual, leg in zip(legs(service), legs(moving), journey['legs'], strict=True):
        _, src, dest, start, end, cases = actual
        check(baseline[1:3] == (src, dest) and baseline[5] == cases, 'route or manifest changed')
        trips.append(dict(origin=SITES[src], target=SITES[dest], cases=cases,
                          service=[baseline[3], baseline[4]], moving=[start, end], stop=leg['stopped']))
    reports = []
    for i, (x, y) in enumerate(zip(service['reports'], moving['reports'], strict=True)):
        if x == y:
            continue
        changes = {k: [v, y[k]] for k, v in x.items() if v != y[k]}
        check(changes.keys() <= {'stock', 'waiting', 'awaitingRide', 'received'}, 'delivery changed')
        reports.append(dict(id=i, office=SITES[x['company']], signed=x['at'],
                            received=x['arrived'], changes=changes))
    cases = []
    for i, (x, y) in enumerate(zip(service['cases'], moving['cases'], strict=True)):
        if x == y:
            continue
        changes = {k: [s, t] for k, s, t in zip(STAGES, pad(x), pad(y), strict=True) if s != t}
        cases.append(dict(id=i, office=SITES[x['company']], changes=changes))
    totals = []
    for row, prefix in [(a, 'before'), (a, 'after'), (b, 'after')]:
        totals.append(dict(finished=row[prefix + '_finished'],
                           by_office=[row[f'{prefix}_{k}_finished'] for k in 'ABC'],
                           wait_s=[row[f'{prefix}_{k}_wait_s'] for k in 'ABC']))
    crew = loan['crew']
    return dict(seed=moving['seed'], crew=crew, members=moving['crews'][crew]['members'],
                speed=journey['speed_mps'], step=moving['step'], cases=len(moving['cases']),
                signed=paper['at'], author=paper['author'], sent=request['sent'],
                accepted=loan['accepted'], confirmed=b['confirmed'], relief=moving['relief'],
                officers=[moving['frames'][k]['officer'] for k in (59, 60)],
                legs=trips, changed_reports=reports, changed_cases=cases, totals=totals)


def pad(case):
    return case['times'] + [None] * (len(STAGES) - len(case['times']))


def generate(rb, out):
    def shift(variant, *args):
        raw = subprocess.check_output([rb, 'battalion', '--seed', '1', '--variant', variant, *args])
        return json.loads(raw)

    moving = shift('half-loan', '--moving')
    result = compare(shift('half-fleet'), shift('half-loan'), moving)
    out.mkdir(exist_ok=True, parents=True)
    (out / 'movement.json').write_text(json.dumps(result, indent=2) + '\n')
    j = moving['journey']
    view = dict(result, sites=dict(zip(SITES, j['sites'], strict=True)), positions=j['positions'],
                build=moving['build'])
    data = json.dumps(view, separators=(',', ':')).replace('<', r'\u003c')
    html = (HERE / 'movement.html').read_text().replace('MOVEMENT_DATA', data)
    (out / 'report.html').write_text(html)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rb', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    generate(args.rb.resolve(), args.out)
