"""Compare the checked-out scenario catalogue, opening clocks and a separate, saved panel."""
import argparse
from collections import Counter, defaultdict
import csv
import json
import math
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import panel_audit as panel
from panel_audit import require

ERAS = ROOT / 'data/eras'
ARCHIVE = ROOT / 'docs/panel/heldout-71847c4.json'
TIMES = ('entered', 'm10', 'm50', 'spoke', 'received', 'nerve', 'wounded')
BRIDGE = '1944-british/benouville-canal-bridge'
ARRIVAL = '1944/drill-kit-arrival'
AIR = '1944/drill-airlift'


def table(path):
    return tomllib.loads(path.read_text())


def evidence(revision):
    """Keep each measurement paired with the definition at its own revision."""
    tools = runpy.run_path(str(ROOT / 'tools/panel'))
    families = table(panel.REGISTRY)['family']
    bands, fits, cases = panel.revision_inventory(revision, tools['bands_of'])
    current = defaultdict(list)
    for b in panel.audit(bands, fits, families, {}):
        current[b['case']].append(b)
    saved, rev, _ = panel.panel_data(ARCHIVE)
    old_bands, old_fits = panel.inventory(rev, tools['bands_of'])
    old = defaultdict(Counter)
    for b in panel.audit(old_bands, old_fits, families, saved):
        if b['role'] != 'held_out':
            continue
        require(b['status'] in ('met', 'miss', 'undefined'), f"incomplete archive {b['case']}")
        old[b['case']][b['status']] += 1
        if b['metric'] in tools['OUTCOME_METRICS']:
            old[b['case']]['outcome'] += 1
    require((current.keys() | old.keys()) <= cases.keys(), 'check without scenario')
    return cases, panel.members(families), current, old


def rosters(raw):
    hashes, rows, warnings, passed = {}, {}, {}, set()
    pack = None
    for line in raw.splitlines():
        if m := re.match(r'check-pack (\S+) \(.*\) · hash (\w+)', line):
            pack, h = m.groups()
            require(pack not in hashes, f'duplicate pack {pack}')
            hashes[pack] = h
        elif line.startswith('check-pack ') and ': ok (' in line:
            passed.add(pack)
        elif m := re.match(r'  warn scenario (\S+): (\d+) of its (\d+) men start off', line):
            key = pack + '/' + m[1]
            warnings[key] = int(m[2])
        elif line.startswith('#coverage '):
            r = json.loads(line[10:])
            key = r['pack'] + '/' + r['scenario']
            require(key not in rows and r['pack'] == pack, f'duplicate or wrong pack {key}')
            rows[key] = r
        elif '  warn ' in line or 'FAIL' in line:
            raise ValueError(line)
    require(passed == hashes.keys(), 'incomplete pack checks')
    require(warnings.keys() <= rows.keys(), 'warning without scenario')
    return hashes, rows, warnings


def catalogue(rev, raw):
    cases, families, current, old = evidence(rev)
    hashes, rows, warnings = rosters(raw)
    packs = {p.parent.name for p in ERAS.glob('*/pack.toml')}
    builtins = set(table(ERAS / 'packs.toml')['order'])
    require(hashes.keys() == packs and builtins <= packs, 'missing or unknown pack')
    require(rows.keys() == cases.keys(), f'roster mismatch {rows.keys() ^ cases.keys()}')
    limits = {(p.parent.name, r['scenario']): r['limit_s'] for p in ERAS.glob('*/*.toml')
              for r in table(p).get('run_limit', [])}
    for key in sorted(rows):
        r, case = rows[key], cases[key]
        pack, name = key.split('/')
        src = ERAS / pack / 'scenarios' / (name + '.toml')
        sc = table(src)
        require(r['wip'] == (case['readiness'] == 'wip') and r['section'] == case['section'],
                f'{key} metadata disagrees')
        bands = current[key]
        before = old.get(key)
        yield dict(build=rev[:12], pack=pack, scenario=name, title=sc['title'],
                   section=r['section'], status=case['readiness'],
                   source='built-in' if pack in builtins else 'directory',
                   pack_hash=hashes[pack], people=r['people'], largest_side=r['largest_side'],
                   units=r['units'], roles=r['roles'], platforms=r['platforms'], radio=int(r['radio']),
                   off_map=warnings.get(key, 0), gallery_s=sc.get('gallery', {}).get('limit_s', 1800),
                   validation_s=limits.get((pack, name), 1800) if bands else '',
                   family=families.get(key, ''),
                   family_fit=int(bands[0]['family_fit']) if bands else '',
                   fitted=sum(c['role'] == 'fitted' for c in bands),
                   held_out=sum(c['role'] == 'held_out' for c in bands),
                   **{'archive_' + field: before[field] if before else ''
                      for field in ['met', 'miss', 'undefined', 'outcome']})


def plan(row):
    key = row['pack'] + '/' + row['scenario']
    yield 'opening', 1, 30
    yield 'opening', 2, 30
    if row['section'] in ('cqb', 'drill', 'other') and row['people'] <= 200:
        yield 'gallery', 1, row['gallery_s']
        if key in (AIR, ARRIVAL):
            yield 'gallery', 2, row['gallery_s']
        if key == AIR:
            yield 'gallery', 7, row['gallery_s']
    if key == BRIDGE:
        for seed in (1, 2):
            yield 'entry', seed, 930


def inspect(row, run, seed, limit):
    """Only six first observations are checked against entry. Allow an event at entry."""
    people, opt, end = run['people'], run['options'], run['end_s']
    require(run['schema'] == 1 and run['build'] == row['build'] and run['pack'] == row['pack']
            and run['hash'] == row['pack_hash'] and opt['scenario'] == row['scenario']
            and opt['seed'] == seed and opt['time_limit_s'] == limit, 'wrong run')
    require(not opt.get('variants') and not opt.get('umpire') and not opt.get('no_whistles')
            and not opt.get('doctrine_off') and not opt.get('doctrine_on'), 'unexpected intervention')
    require(0 < end <= limit and len(people) == row['people'], 'end or roster mismatch')
    for i, p in enumerate(people):
        require(i == p['id'], f'wrong person {i}')
        entry = p['entered']
        for field in TIMES:
            t = p[field]
            if t is not None:
                require(entry is not None and math.isfinite(t) and 0 <= entry <= t <= end,
                        f'person {i} {field} at {t}, entry {entry}, end {end}')
        if p['m50'] is not None:
            require(p['m10'] is not None and p['m10'] <= p['m50'], f'crossing order {i}')
    return dict(end_s=end, engine_label=run['end'], at_limit=int(end == limit),
                spoke_at_zero=sum(p['spoke'] == 0 for p in people),
                **{field: sum(p[field] is not None for p in people) for field in TIMES})


def compare(short, long):
    """The longer run can include new events on the tick that starts at the cutoff."""
    require(short['options']['seed'] == long['options']['seed'], 'unpaired seeds')
    cutoff = short['end_s']
    require(long['end_s'] >= cutoff, 'longer window ended earlier')
    def prefix(p):
        return (p['id'], p['root'], p['unit'],
                *(t if t is not None and t < cutoff else None for t in (p[k] for k in TIMES)))
    return sum(prefix(a) != prefix(b)
               for a, b in zip(short['people'], long['people'], strict=True))


def save(path, rows):
    with path.open('x', newline='') as f:
        writer = csv.DictWriter(f, fieldnames=rows[0].keys(), lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def collect(out, cache, rb, revision):
    """Use one process at a time. A populated directory can be checked without an executable."""
    def read(path, *args):
        path = cache / path
        if not path.exists():
            require(rb, f'no result {path}, supply --rb to measure')
            path.parent.mkdir(parents=True, exist_ok=True)
            data = subprocess.check_output([rb, *args], cwd=ROOT,
                                           env=dict(os.environ, RB_WIP='1', RB_THREADS='1',
                                                    RB_SIM_THREADS='1'))
            with path.open('xb') as f:
                f.write(data)
        return path.read_text()

    require(not panel.git('status', '--porcelain', '--', 'data/eras', 'crates',
                          'docs/panel/families.toml'), 'commit engine, registry and pack edits first')
    require(not panel.git('diff', '--name-only', revision, '--', 'data/eras', 'crates',
                          'docs/panel/families.toml'), 'checkout differs from measured sources')
    raw = read('coverage', 'check-pack', '--coverage', *sorted(p.parent for p in ERAS.glob('*/pack.toml')))
    inventory = list(catalogue(revision, raw))
    windows = []
    for row in inventory:
        key = row['pack'] + '/' + row['scenario']
        short = {}
        for kind, seed, limit in plan(row):
            path = f'{seed}.{limit}/{key}.json'
            run = json.loads(read(path, 'chronology', '--pack', ERAS / row['pack'],
                                  '--scenario', row['scenario'], '--seed', str(seed), '--limit', str(limit)))
            try:
                counts = inspect(row, run, seed, limit)
            except ValueError as e:
                raise ValueError(f'{path} {e}') from e
            changes = ''
            if kind == 'opening':
                short[seed] = run
            elif seed in short:
                changes = compare(short[seed], run)
            windows.append(dict(case=key, window=kind, seed=seed, limit_s=limit,
                                **counts, prefix_changes=changes))
            if seed == 1 and kind == 'opening':
                roots = Counter(p['root'] for p in run['people'])
                row.update(roots=len(roots), largest_root=max(roots.values()),
                           held_at_30=row['people'] - counts['entered'])
        require(short[1]['people'] and
                [(p['id'], p['unit'], p['root']) for p in short[1]['people']] ==
                [(p['id'], p['unit'], p['root']) for p in short[2]['people']],
                f'{key} roster identity changed across seeds')
    save(out / 'inventory.csv', inventory)
    save(out / 'windows.csv', windows)


def render(folder, out):
    def read(file):
        with (folder / file).open(newline='') as f:
            return list(csv.DictReader(f))
    rows, windows = read('inventory.csv'), read('windows.csv')
    expected = set()
    for r in rows:
        for field in ('people', 'gallery_s'):
            r[field] = int(r[field])
        for kind, seed, limit in plan(r):
            expected.add((r['pack'] + '/' + r['scenario'], kind, seed, limit))
    observed = {(w['case'], w['window'], int(w['seed']), int(w['limit_s'])) for w in windows}
    require(len(expected) == len(windows) and observed == expected, 'incomplete or duplicate windows')
    data = json.dumps([rows, windows], ensure_ascii=False).replace('<', r'\u003c')
    # Keep the offline report and its links self-contained.
    (out / 'review.txt').write_bytes((HERE / 'README.md').read_bytes())
    for r in rows:
        source = f"data/eras/{r['pack']}/scenarios/{r['scenario']}.toml"
        target = out / 'scenarios' / r['pack'] / (r['scenario'] + '.toml')
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(panel.git('show', r['build'] + ':' + source))
    html = (HERE / 'template.html').read_text().replace('/*DATA*/', data)
    with (out / 'report.html').open('x') as f:
        f.write(html)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--rb', type=Path, help='measure the windows instead of displaying stored results')
    p.add_argument('--cache', type=Path, help='read or retain raw observations here')
    p.add_argument('--rev', default='HEAD', help='source commit matching the executable')
    p.add_argument('--out', type=Path, required=True, help='new output folder')
    args = p.parse_args()
    args.out.mkdir(parents=True)
    folder = HERE
    if args.rb or args.cache:
        folder = args.out
        collect(folder, args.cache or folder / 'raw', args.rb and args.rb.resolve(),
                panel.revision(args.rev))
    render(folder, args.out)


if __name__ == '__main__':
    main()
