"""Replay the selected anomalies. These cases were chosen after inspection."""
import argparse
from collections import Counter
import csv
import json
import os
from pathlib import Path
import runpy
import subprocess

from review import BRIDGE, ERAS, HERE, ROOT, require, table

REPLAYS = [
    ('rorke', '1879/rorke-first-assaults', 30),
    ('drill1879', '1879/drill-open-ground-1879', 30),
    ('thyrea', 'classical/thyrea', 240),
    ('bridge', BRIDGE, 930),
    ('drill-kit-via', '1944/drill-kit-via', 2),
]


def summarize(name, r, pack, scenario):
    if name == 'thyrea':
        orders = runpy.run_path(str(HERE.parent / 'thyrea/audit.py'))['orders']
        events = [e for e in r['events2'] if e[1] == 'surrender']
        return dict(orders=[[m['time_s'], m['side']] for m in orders(r)],
                    first_surrender=min((e[0] for e in events), default=None),
                    surrendered=len({e[2] for e in events}),
                    surrendered_95_to_97=len({e[2] for e in events if 95 <= e[0] < 97}))
    if name in ('rorke', 'drill1879'):
        why = {(t, i): r['reasons'][idx] for t, kind, i, _, idx, _ in r['trace'] if kind == 'reason'}
        senders = Counter((m['t'], why.get((m['t'], m['from']), 'unknown')) for m in r['msgs'])
        return dict(distinct_senders=len({m['from'] for m in r['msgs']}),
                    messages=Counter(m['text'].split(': ', 1)[-1] for m in r['msgs']),
                    reasons=[[t, reason, count] for (t, reason), count in sorted(senders.items())])
    # All scheduled groups have entered by the first selected frame. Use strict
    # inequalities because the replay rounds to decimetres at the boundary.
    w, h = table(ERAS / pack / 'scenarios' / (scenario + '.toml'))['map']['size_m']
    start = 901 if name == 'bridge' else 1
    samples = {int(f['t']): {i for i, (x, y, *_) in enumerate(f['p'])
                             if x < 0 or x > w or y < 0 or y > h}
               for f in r['frames'] if f['t'] >= start}
    require(sorted(samples) == list(range(start, int(r['duration']) + 1)), 'incomplete edge samples')
    stayed = set.intersection(*samples.values())
    receipts = {}
    for t, kind, i, message, *_ in r['trace']:
        if kind == 'recv' and i in stayed and t >= start:
            receipts.setdefault(i, [t, message])
    return dict(first_sample=start, outside_first=sorted(samples[start]),
                outside_throughout=sorted(stayed), first_receipt_time_id=receipts)


def collect(folder, rb, inventory):
    env = dict(os.environ, RB_WIP='1', RB_THREADS='1', RB_SIM_THREADS='1')
    for name, case, limit in REPLAYS:
        row = inventory[case]
        for seed in ([1] if name in ('bridge', 'drill-kit-via') else [1, 2]):
            path = folder / (f'{name}-{seed}.json' if name not in ('bridge', 'drill-kit-via')
                             else f'{name}.json')
            if not path.exists():
                subprocess.run([rb, 'replay', '--pack', ERAS / row['pack'], '--scenario', row['scenario'],
                                '--seed', str(seed), '--limit', str(limit), '--out', path],
                               cwd=ROOT, env=env, check=True)
            r = json.loads(path.read_bytes())
            meta = r['meta']
            require(all(meta[k] == row[k] for k in ('build', 'pack', 'scenario', 'pack_hash'))
                    and meta['seed'] == seed and r['duration'] == limit, f'wrong replay {case}')
            yield dict(case=case, build=row['build'], seed=seed, seconds=limit,
                       **summarize(name, r, row['pack'], row['scenario']))
            del r
    for key in ('1944/brecourt', '1916/flers-d1-1916'):
        row = inventory[key]
        path = folder / (row['scenario'] + '.log')
        if not path.exists():
            with path.open('xb') as f:
                subprocess.run([rb, 'validate', '--pack', ERAS / row['pack'], '--only', row['scenario'],
                                '--runs', '4', '--seed0', '1', '--stats'], cwd=ROOT, env=env,
                               stdout=f, check=True)
        lines = path.read_text().splitlines()
        header, = [json.loads(l.split(' ', 1)[1]) for l in lines if l.startswith('#experiment-json ')]
        stats = [l.split(' | ', 1)[0].split()[1:4] for l in lines if l.startswith('#stat ')]
        require(all(header[k] == row[k] for k in ('build', 'pack', 'pack_hash'))
                and header['options']['scenario'] == row['scenario']
                and [s['seed'] for s in header['seeds']] == [1, 2, 3, 4]
                and header['options']['time_limit_s'] == int(row['validation_s'])
                and len(stats) == int(row['fitted']) + int(row['held_out']), f'wrong validation {key}')
        yield dict(case=key, build=row['build'], seeds=header['seeds'],
                   lo_hi_value_in_file_order=[list(map(float, s)) for s in stats])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rb', type=Path, required=True)
    parser.add_argument('--cache', type=Path, required=True)
    parser.add_argument('--inventory', type=Path, default=HERE / 'inventory.csv')
    args = parser.parse_args()
    with args.inventory.open() as f:
        inventory = {r['pack'] + '/' + r['scenario']: r for r in csv.DictReader(f)}
    args.cache.mkdir(exist_ok=True, parents=True)
    print(json.dumps(list(collect(args.cache.resolve(), args.rb.resolve(), inventory)), indent=2))
