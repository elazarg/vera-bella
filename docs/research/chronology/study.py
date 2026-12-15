"""Rebuild or verify the historical opening windows. Check the benchmark against its source times independently."""
import argparse
import csv
import json
import math
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
BASE = '7660cb3320ba'
REVISED = '5352500b7051'
TIMES = ('entered', 'm10', 'm50', 'spoke', 'received', 'nerve', 'wounded')
COLUMNS = ('id', 'unit', *TIMES)
BRIDGE = 'benouville-canal-bridge'
# name, pack, length in seconds, seeds, groups. The groups are disjoint.
# Only entry dates corroborated by the setup are hard checks. A planned
# departure or the time an observer saw someone is not an entry condition.
LANDINGS = {
    'First landing': (0, ['25 Pln', 'D Coy HQ', 'RE 91']),
    'Second landing': (60, ['24 Pln', 'RE 92']),
    'Third landing': (90, ['14 Pln', 'RE 93']),
    'River transfer': (900, ['17 Pln']),
}
FOLLOWERS = {'6th KOYLI': (900, ['6th KOYLI bombing parties'])}
CASES = {
    BRIDGE: ('1944-british', 930, 4, LANDINGS),
    'merville-battery-breach': ('1944-british', 180, 4,
        {f'Party {i}': (900, [f'Assault party {i}']) for i in range(1, 5)}),
    'flers-d1-1916': ('1916', 930, 4, FOLLOWERS),
    'flers-d1-notank-1916': ('1916', 930, 4, FOLLOWERS),
    'rorke-first-assaults': ('1879', 30, 2, {
        'First body': (None, ['iNdluyengwe']),
        'Following body': (None, ['uThulwana and uDloko (part)']),
    }),
}


# Sizes are properties of the simulated roster. They are not historical estimates.
SIZES = {'First landing': 29, 'Second landing': 27, 'Third landing': 27,
         'River transfer': 24, '6th KOYLI': 41, 'First body': 601,
         'Following body': 401, **{f'Party {i}': 12 for i in range(1, 5)}}


def require(value, message):
    if not value:
        raise ValueError(message)


def runs():
    for name, (pack, horizon, count, _) in CASES.items():
        for seed in range(1, count + 1):
            for version in (('old', 'new') if name == BRIDGE else ('old',)):
                yield version, name, seed, pack, horizon


def run_key(version, name, seed):
    return f'{version}-{name}-{seed}'


def measure(rb, folder, revision):
    """Read committed packs in scratch space. The executable is common to all pairs."""
    for version, rev in [('old', BASE), ('new', revision)]:
        sha = subprocess.check_output(['git', 'rev-parse', '--verify', '--end-of-options',
                                       f'{rev}^{{commit}}'], cwd=ROOT, text=True).strip()
        with tempfile.TemporaryDirectory() as tmp:
            with subprocess.Popen(['git', 'archive', sha, 'data/eras'], cwd=ROOT,
                                  stdout=subprocess.PIPE) as proc:
                with tarfile.open(fileobj=proc.stdout, mode='r|') as archive:
                    archive.extractall(tmp, filter='data')
                require(proc.wait() == 0, 'pack export failed')
            for v, name, seed, pack, horizon in runs():
                if v != version:
                    continue
                key = run_key(v, name, seed)
                print(key, flush=True)
                cmd = [rb, 'chronology', '--pack', Path(tmp)/'data/eras'/pack,
                       '--scenario', name, '--seed', str(seed), '--limit', str(horizon)]
                data = subprocess.check_output(cmd, cwd=ROOT, env=dict(os.environ, RB_WIP='1'))
                (folder / f'{key}.json').write_bytes(data)


def select(people, names):
    """A missing or ambiguous top-level name must not silently shrink the denominator."""
    selected = [r for r in people if r['unit'] in names]
    for name in names:
        require(len({p['root'] for p in selected if p['unit'] == name}) == 1,
                f'missing or ambiguous root {name}')
    return [[p[k] for k in COLUMNS] for p in selected]


def collect(folder, revision):
    records = []
    pairs = {}
    builds = set()
    hashes = {}
    for v, name, seed, pack, horizon in runs():
        key = run_key(v, name, seed)
        raw = json.loads((folder / f'{key}.json').read_text())
        opts = raw['options']
        people = raw['people']
        require(raw['schema'] == 1 and raw['pack'] == pack and
                (opts['scenario'], opts['seed'], opts['time_limit_s']) == (name, seed, horizon), key)
        require(opts['lod'] and not opts['variants'] and not opts.get('doctrine_off')
                and not opts.get('doctrine_on'), f'nonstandard options {key}')
        builds.add(raw['build'])
        require(hashes.setdefault((v, pack), raw['hash']) == raw['hash'], f'mixed packs {key}')
        require([p['id'] for p in people] == list(range(len(people))), f'roster {key}')
        if name == BRIDGE:
            identity = (opts, [(p['id'], p['unit'], p['root']) for p in people])
            require(pairs.setdefault(seed, identity) == identity, f'unpaired {key}')
        groups = {g: select(people, names) for g, (_, names) in CASES[name][3].items()}
        records.append(dict(case=name, version=v, seed=seed, pack=raw['hash'],
                            end=raw['end_s'], roster=len(people), groups=groups))
    require(len(builds) == 1, 'mixed builds')
    return dict(schema=1, build=builds.pop(), baseline=BASE, revision=revision,
                columns=list(COLUMNS), runs=records)


def half(times):
    seen = sorted(t for t in times if t is not None)
    return seen[(len(times)-1)//2] if seen and 2*len(seen) >= len(times) else None


def before(t, bound):
    return t is not None and t < bound


def summarize(rows, bound):
    out = dict(n=len(rows))
    for key in TIMES:
        ts = [p[key] for p in rows]
        out[key] = sum(t is not None for t in ts)
        out[f'early_{key}'] = None if bound is None else sum(before(t, bound) for t in ts)
        if key in ('m10', 'm50'):
            out[f'half_{key}_s'] = half(ts)
    out['early_any_event'] = None if bound is None else sum(
        any(before(p[k], bound) for k in TIMES[1:]) for p in rows)
    return out


def check(data):
    require(data['schema'] == 1 and data['columns'] == list(COLUMNS), 'columns')
    expected = list(runs())
    require(len(data['runs']) == len(expected), 'incomplete study')
    summary, original = [], {}
    for run, (v, name, seed, _, horizon) in zip(data['runs'], expected):
        key = run_key(v, name, seed)
        require((run['case'], run['version'], run['seed']) == (name, v, seed), key)
        require(0 < run['end'] <= horizon, f'bad observation window {key}')
        groups = CASES[name][3]
        require(set(run['groups']) == set(groups), f'group mismatch {key}')
        ids = set()
        for group, (bound, units) in groups.items():
            rows = [dict(zip(COLUMNS, row, strict=True)) for row in run['groups'][group]]
            require({p['unit'] for p in rows} == set(units), f'group labels {key}')
            require(len(rows) == SIZES[group], f'roster change {key} {group}')
            for p in rows:
                require(p['id'] not in ids and 0 <= p['id'] < run['roster'], f'person ID {key}')
                ids.add(p['id'])
                for k in TIMES:
                    t = p[k]
                    require(t is None or (type(t) in (int, float) and math.isfinite(t)
                            and 0 <= t <= run['end']), f'bad time {key} {k}')
                    if k != 'entered' and t is not None:
                        require(p['entered'] is not None and p['entered'] <= t,
                                f'event before presence {key} person {p["id"]} {k}')
                require(p['m50'] is None or p['m10'] is not None and p['m10'] <= p['m50'],
                        f'out-of-order movement {key}')
            if name == BRIDGE:
                roster = [(p['id'], p['unit']) for p in rows]
                require(original.setdefault((seed, group), roster) == roster, f'unpaired {key}')
                target = bound if v == 'new' else 0
                require(run['end'] > target and all(p['entered'] == target for p in rows),
                        f'wrong or unobserved entry {key} {group}')
            if name.startswith('flers-'):
                require(all(p['entered'] == 0 for p in rows), f'waiting group hidden {key}')
            summary.append(dict(case=name, version=v, seed=seed, group=group,
                                end_s=run['end'], reference_s=bound,
                                covered=None if bound is None else run['end'] >= bound,
                                **summarize(rows, bound)))
    return summary


def publish(data, dest):
    summary = check(data)
    dest.mkdir(parents=True, exist_ok=True)
    with (dest/'summary.csv').open('w', newline='') as f:
        writer = csv.DictWriter(f, list(summary[0]), lineterminator='\n')
        writer.writeheader()
        writer.writerows(summary)
    # One line per group of observations, no derived event times.
    compact = json.dumps(data, ensure_ascii=False, separators=(',', ':'))
    (dest/'evidence.json').write_text(compact.replace('},{"case":', '},\n{"case":')+'\n')
    html = (HERE/'template.html').read_text()
    (dest/'report.html').write_text(html.replace('__EVIDENCE__', compact.replace('<',r'\u003c')))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    src = parser.add_mutually_exclusive_group()
    src.add_argument('--rb', type=Path, help='measure both revisions with this executable')
    src.add_argument('--raw', type=Path, help='read completed chronology jobs')
    parser.add_argument('--revision', default=REVISED, help='compare this Bénouville revision to the original')
    parser.add_argument('--out', required=True, type=Path)
    args = parser.parse_args()
    if args.rb or args.raw:
        with tempfile.TemporaryDirectory() as tmp:
            folder = args.raw or Path(tmp)
            revision = subprocess.check_output(
                ['git', 'rev-parse', '--verify', '--short=12', '--end-of-options',
                 f'{args.revision}^{{commit}}'], cwd=ROOT, text=True).strip()
            if args.rb:
                measure(args.rb.resolve(), folder, revision)
            data = collect(folder, revision)
    else:
        if args.revision != REVISED:
            parser.error('--revision requires measurements')
        data = json.loads((HERE/'evidence.json').read_text())
    publish(data, args.out)
    print(f'{len(data["runs"])} windows checked. Wrote {args.out}')


if __name__ == '__main__':
    main()
