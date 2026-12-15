"""Produce the paired summaries and an offline watch comparison from fresh or saved ledgers."""
import argparse
import base64
import csv
import gzip
from hashlib import sha256
import json
from pathlib import Path
from statistics import mean
import subprocess

from audit import HERE, MODES, PEOPLE, RELIEF, audit, calls, check

FIELDS = ['queue_boat_s', 'shore_person_s', 'berth_boat_s', 'delivered']


def measures(r):
    values = dict(shore_person_s=r['shore_person_s'], berth_boat_s=r['berth_boat_s'],
                  delivered=r['counts'][3])
    if 'queue_boat_s' in r:
        values['queue_boat_s'] = r['queue_boat_s']
    return values


def summarize(group):
    row = dict(mean_counts=[round(mean(r['counts'][k] for r in group), 4) for k in range(4)],
               mean_shore_min=round(mean(r['shore_person_s'] for r in group)/(60*PEOPLE), 4),
               mean_berth_min=round(mean(r['berth_boat_s'] for r in group)/60, 4))
    if 'queue_boat_s' in group[0]:
        row.update(mean_queue_min=round(mean(r['queue_boat_s'] for r in group)/60, 4),
                   shifts_with_report_crossing=sum(any(s['sent'] < RELIEF <= s['arrived']
                                                       for s in r['slips'] if s['arrived'] is not None)
                                                   for r in group))
    return row


def compare(a, b):
    def delta(k):
        d = [measures(y)[k]-measures(x)[k] for x, y in zip(a, b, strict=True)]
        return dict(mean=round(mean(d), 4), low=min(d), high=max(d),
                    lower=sum(n < 0 for n in d), same=d.count(0), higher=sum(n > 0 for n in d))
    return {k: delta(k) for k in FIELDS if k in measures(a[0])}


def trace(a, b):
    """First changed call in each pair, including the officer's evidence and first seat."""
    def record(c, v, r):
        s = r['slips'][c['paper']]
        delay = v['inputs'][1][0][0]
        return dict(at=c['at'], boat=v['boat']+1, trip=v['number']+1, team=c['team']+1,
                    sent=s['sent'], receipt=s['arrived'], ready=v['beach']+delay,
                    first_boarded=next(iter(c['boarded']), None))
    for (c, v), (d, w) in zip(calls(a), calls(b), strict=True):
        if (c['at'], c['team'], v['boat'], v['number']) != (d['at'], d['team'], w['boat'], w['number']):
            return dict(seed=a['seed'], load=c['load']+1, register=record(c, v, a), recheck=record(d, w, b))


def report(data, original, out):
    archive = json.loads((HERE.parent/'wwii/results.json').read_bytes())['shore']['sha256']
    check(sha256(original).hexdigest() == archive, 'original ledger changed')
    base = json.loads(original)['runs'][::4]
    rows = audit(data)
    groups = dict(original=base, **{mode: rows[i::4] for i, mode in enumerate(MODES)})
    changes = []
    for a, b in zip(groups['register'], groups['recheck'], strict=True):
        first = trace(a, b)
        if first:
            changes.append(first)
    pairs = [('original', 'direct'), ('direct', 'continuous'),
             ('continuous', 'register'), ('register', 'recheck')]
    summary = dict(original_sha256=archive, seeds=len(base),
                   means={k: summarize(g) for k, g in groups.items()},
                   differences={f'{a}_to_{b}': compare(groups[a], groups[b]) for a, b in pairs},
                   first_changed_calls=changes,
                   delivery_changes=[dict(seed=x['seed'], direct=x['counts'], continuous=y['counts'],
                                          direct_last=x['offshore'][-1], continuous_last=y['offshore'][-1])
                                     for x, y in zip(groups['direct'], groups['continuous'], strict=True)
                                     if x['counts'][3] != y['counts'][3]])
    # A whole-voyage total could hide shifts in individual boarding times.
    def boards(r):
        return [(v['boat'], v['number'], c['boarded'], c['handoff']) for c, v in calls(r)]
    summary['recheck_different_boarding_or_handoff'] = [
        x['seed'] for x, y in zip(groups['register'], groups['recheck'], strict=True)
        if boards(x) != boards(y)]
    out.mkdir(exist_ok=True, parents=True)
    (out/'results.json').write_text(json.dumps(summary, indent=2)+'\n')
    with (out/'shifts.csv').open('w', newline='') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(['seed', 'mode', 'ashore', 'boats', 'lifeboat', 'delivered',
                         'shore_person_s', 'berth_boat_s', 'queue_boat_s'])
        for i in range(len(base)):
            for mode, group in groups.items():
                r = group[i]
                writer.writerow([i+1, mode, *r['counts'], r['shore_person_s'], r['berth_boat_s'],
                                 r.get('queue_boat_s', '')])
    # Retain every pairing. Strip projected inputs except readiness of the first passenger.
    for r in rows:
        for v in r['boats']:
            v['first'] = v.pop('inputs')[1][0][0]
    payload = json.dumps(dict(data, summary=summary), separators=(',', ':')).encode()
    compressed = base64.b64encode(gzip.compress(payload, mtime=0)).decode('ascii')
    html = (HERE/'template.html').read_text().replace('SHORE_GZIP', compressed)
    (out/'report.html').write_text(html)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument('--rb', type=Path)
    source.add_argument('--input', type=Path, help='directory containing original.json and watch.json')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if args.input:
        original = (args.input/'original.json').read_bytes()
        watch = (args.input/'watch.json').read_bytes()
    else:
        command = [args.rb.resolve(), 'embark']
        original = subprocess.check_output(command)
        watch = subprocess.check_output([*command, '--watch'])
    report(json.loads(watch), original, args.out)
