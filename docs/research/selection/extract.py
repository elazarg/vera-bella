"""Rebuild descriptive selection checks, excluding individual outcomes and narrative."""
import argparse
from collections import Counter, defaultdict
import csv
from datetime import date, timedelta
import hashlib
import io
import json
from pathlib import Path
import urllib.request

REV = 'ac4ec7822aa8fe92fe9aa4d011c88c02eca00131'
URL = 'https://raw.githubusercontent.com/jrnold/acw_battle_data/' + REV + '/build/acw_battle_data/'
SHA = {
    'dyer_engagements.csv': '04e78b1faed817fa6d3db79ddb4ce1dd209c961b69c1620401c57e0c91e54280',
    'dyer_to_cwsac.json': 'fbbe0aeabb0de8b8c63ff8207035500d016900ebe1c99a7105e4726998919803',
    'cwsac_battles.csv': '952b5d08402a7b77a42de709a87cd96540e460dd6fd4911d30574b5ad3585f1f',
    'phisterer_engagements.csv': 'bdd76f2d223b27f6456e7f0a6b89b9948f7a9ba68b9362c61325f99d7ce89637',
}


def load(name, local):
    if local:
        data = (local / name).read_bytes()
    else:
        with urllib.request.urlopen(URL + name, timeout=45) as response:
            data = response.read(4_000_000)
    if hashlib.sha256(data).hexdigest() != SHA[name]:
        raise ValueError(f'Unexpected content for {name}')
    if name.endswith('.json'):
        return json.loads(data)
    return list(csv.DictReader(io.StringIO(data.decode('utf-8-sig'))))


def write(path, rows):
    with path.open('w', newline='') as out:
        writer = csv.DictWriter(out, list(rows[0]), lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def summary(rows):
    return dict(records=len(rows), total_present=sum(r['total_present'] for r in rows),
                single_day=sum(r['single_day'] for r in rows),
                skirmish=sum(r['type'] == 'Skirmish' for r in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--local', type=Path, help='directory containing the four pinned source files')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    dyer, links, principal, phisterer = (load(f, args.local) for f in SHA)
    ids = {r['slug'] for r in dyer}
    codes = {r['battle'] for r in principal}
    if len(ids) != len(dyer) or len(codes) != len(principal):
        raise ValueError('Non-unique source key')
    matches = defaultdict(set)
    for link in links:
        for slug in link['battles_from']:
            for code in link['battles_cwsac']:
                if slug not in ids or code not in codes:
                    raise ValueError('Unknown linkage key')
                matches[slug].add(code)
    rows = []
    for r in dyer:
        start, end = (date.fromisoformat(r[x]) for x in ['start_date', 'end_date'])
        if start > end:
            raise ValueError('Invalid date interval')
        rows.append(dict(id=hashlib.sha256(r['slug'].encode()).hexdigest()[:16],
                         start=start, state=r['state'], type=r['event_type'],
                         single_day=int(start == end), total_present=int(bool(r['casualties'].strip())),
                         principal_ids=' '.join(sorted(matches.get(r['slug'], ())))))
    if len({r['id'] for r in rows}) != len(rows):
        raise ValueError('Short key collision')
    stats = dict(source=URL, sha256=SHA, rows=len(rows), principal=len(principal),
                 linked_principal=len(set().union(*matches.values())),
                 principal_numeric_strength=sum(bool(r['strength']) for r in principal))
    for link in [True, False]:
        group = [r for r in rows if bool(r['principal_ids']) == link]
        stats['linked' if link else 'unlinked'] = dict(
            all=summary(group), skirmish_only=summary([r for r in group if r['type'] == 'Skirmish']),
            single_day=summary([r for r in group if r['single_day']]))
    # Prespecify one era and calendar year. Equality is at the state-day level
    # only. Two registers may include different events on the same date.
    counts = defaultdict(Counter)
    for r in rows:
        if r['state'] == 'Virginia' and r['start'].year == 1863:
            counts[r['start']]['dyer'] += 1
    unknown = Counter()
    for name, source in [('principal', principal), ('phisterer', phisterer)]:
        for r in source:
            if r['state'] != 'VA' or not r['start_date'].startswith('1863-'):
                continue
            day = date(*map(int, r['start_date'].split('-')))
            if r.get('monthonly') == 'True':
                unknown[day.month] += 1
                continue
            counts[day][name] += 1
    daily = []
    patterns = Counter()
    for i in range(365):
        day = date(1863, 1, 1) + timedelta(days=i)
        fields = {k: counts[day][k] for k in ('dyer', 'phisterer', 'principal')}
        patterns['+'.join(k for k, v in fields.items() if v) or 'none'] += 1
        daily.append(dict(date=day, **fields))
    stats['virginia_1863'] = dict(days=patterns, phisterer_month_only=unknown,
                                  totals={k: sum(r[k] for r in daily) for k in fields})
    args.out.mkdir(parents=True, exist_ok=True)
    write(args.out / 'register.csv', rows)
    write(args.out / 'virginia-1863.csv', daily)
    (args.out / 'statistics.json').write_text(json.dumps(stats, indent=2, sort_keys=True) + '\n')


if __name__ == '__main__':
    main()
