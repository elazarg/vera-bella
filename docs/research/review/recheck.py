"""Run the bounded checks after the catalogue review. Print one compact JSON record."""
import argparse
import csv
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import tempfile

from followup import summarize
from review import ARRIVAL, BRIDGE, ERAS, HERE, ROOT, compare, inspect, require, rosters, table

CONTROL = '1863/little-round-top-1863'
VIA = '1944/drill-kit-via'
OPEN = {'1879/drill-open-ground-1879': 'drill1879', '1879/rorke-first-assaults': 'rorke'}
PAIRS = {ARRIVAL: 600, '1944/cqb-pair-grenade': 180, '1944/cqb-team-supported': 180}


def fingerprint(run):
    # Compare the complete previous chronology, including order and identity.
    same = {k: v for k, v in run.items() if k not in ('build', 'stop')}
    return sha256(json.dumps(same, sort_keys=True).encode()).hexdigest()


def collect(rb, scratch):
    env = dict(os.environ, RB_WIP='1', RB_SIM_THREADS='1', RB_THREADS='1')

    def execute(*args):
        return subprocess.check_output([rb, *args], cwd=ROOT, env=env, text=True)

    packs = sorted(p.parent for p in ERAS.glob('*/pack.toml'))
    hashes, rows, warnings = rosters(execute('check-pack', '--coverage', *packs))
    with (HERE / 'inventory.csv').open() as f:
        expected = {r['pack'] + '/' + r['scenario']: int(r['people']) for r in csv.DictReader(f)}
    require(not warnings and {k: v['people'] for k, v in rows.items()} == expected, 'rosters or edges')
    out = dict(packs=len(hashes), rosters=len(rows), openings=[], control=[], edges=[], windows=[])
    builds = set()

    def run(case, seed, limit, replay=False):
        pack, name = case.split('/')
        args = ['--pack', ERAS / pack, '--scenario', name, '--seed', str(seed), '--limit', str(limit)]
        if replay:
            path = scratch / f'{name}-{seed}-{limit}.json'
            execute('replay', *args, '--out', path)
            r = json.loads(path.read_bytes())
            m = r['meta']
            require((m['pack_hash'], m['scenario'], m['seed']) == (hashes[pack], name, seed),
                    'wrong replay')
            builds.add(m['build'])
        else:
            r = json.loads(execute('chronology', *args))
            builds.add(r['build'])
            inspect(dict(rows[case], build=r['build'], pack_hash=hashes[pack]), r, seed, limit)
        require(r['stop']['limit_s'] == limit, 'wrong observation time')
        return r

    for seed in (1, 2):
        for case, key in OPEN.items():
            r = run(case, seed, 30, True)
            obs = summarize(key, r, *case.split('/'))
            require(r['duration'] == 30, 'short opening')
            out['openings'].append(dict(case=case, seed=seed, senders=obs['distinct_senders'],
                                        reports=obs['reasons']))
        out['control'].append(dict(case=CONTROL, seed=seed, sha256=fingerprint(run(CONTROL, seed, 30))))
        for case, start, limit in [(VIA, 1, 600), (BRIDGE, 901, 930)]:
            r = run(case, seed, limit, True)
            w, h = table(ERAS / rows[case]['pack'] / 'scenarios' /
                         (rows[case]['scenario'] + '.toml'))['map']['size_m']
            samples = [f for f in r['frames'] if f['t'] >= start]
            require([f['t'] for f in samples] == list(range(start, int(r['duration']) + 1))
                    and samples and all(len(f['p']) == expected[case] for f in samples), 'missing positions')
            outside = {i for f in samples for i, (x, y, *_) in enumerate(f['p'])
                       if x < 0 or x > w or y < 0 or y > h}
            require(not outside, f'{case} outside {outside}')
            out['edges'].append(dict(case=case, seed=seed, people=expected[case],
                                     first_s=start, last_s=samples[-1]['t'], outside=len(outside)))
            del r, samples
        for case, limit in PAIRS.items():
            short, long = (run(case, seed, n) for n in [30, limit])
            require(compare(short, long) == 0, 'different early observations')
            for r in (short, long):
                s = r['stop']
                entries = Counter(p['entered'] for p in r['people'] if p['entered'] is not None)
                require(s['end_s'] == r['end_s'] and s['gallery_s'] == limit, 'inconsistent clocks')
                out['windows'].append(dict(case=case, seed=seed, limit_s=s['limit_s'], result=r['end'],
                                           rule=s['rule'], deadline=s['deadline_rule'], met_s=s['met_s'],
                                           end_s=s['end_s'], entries=sorted(entries.items())))
    require(len(builds) == 1, 'mixed builds')
    return out


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rb', type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as d:
        print(json.dumps(collect(args.rb.resolve(), Path(d)), indent=2))
