import copy
import csv
import json
from pathlib import Path
import unittest

import review


class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.row = dict(pack='one', scenario='arrival', pack_hash='abc', build='123', people=1)
        self.person = dict.fromkeys(review.TIMES)
        self.person.update(id=0, unit='Group', root=1)
        self.run = dict(schema=1, pack='one', hash='abc', build='123', end_s=30,
                        end='DefenderHeld', people=[self.person],
                        options=dict(scenario='arrival', seed=1, time_limit_s=30))

    def check_run(self):
        return review.inspect(self.row, self.run, 1, 30)

    def test_label_does_not_imply_uninterrupted_follow_up(self):
        r = self.check_run()
        self.assertEqual((r['at_limit'], r['entered']), (1, 0))
        self.person.update(entered=20, received=20)
        self.assertEqual(self.check_run()['received'], 1)

    def test_presence_and_order(self):
        for values in (dict(spoke=0), dict(entered=10, received=9), dict(entered=0, nerve=31),
                       dict(entered=0, m50=10), dict(entered=0, m50=10, m10=11),
                       dict(entered=float('nan'))):
            with self.subTest(values=values), self.assertRaises(ValueError):
                self.person.update(dict.fromkeys(review.TIMES))
                self.person.update(values)
                self.check_run()

    def test_wrong_run_or_short_roster(self):
        for key, value in [('build', 'other'), ('hash', 'other'), ('people', [])]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                review.inspect(self.row, {**self.run, key: value}, 1, 30)
        with self.assertRaises(ValueError):
            review.inspect(self.row, self.run, 2, 30)

    def test_shared_window_is_half_open(self):
        follow = copy.deepcopy(self.run)
        follow['end_s'] = 100
        follow['people'][0]['entered'] = 30
        self.assertEqual(review.compare(self.run, follow), 0)
        follow['people'][0]['entered'] = 29
        self.assertEqual(review.compare(self.run, follow), 1)

    def test_duplicate_coverage(self):
        raw = 'check-pack one (one) · hash aaa · 1 files\n'
        line = '#coverage {"pack":"one","scenario":"test"}\n'
        with self.assertRaises(ValueError):
            review.rosters(raw + line + line)

    def test_followup_matches_chronology(self):
        folder = Path(__file__).parent
        with (folder / 'windows.csv').open() as f:
            windows = {(w['case'], int(w['seed'])): w for w in csv.DictReader(f)
                       if w['window'] == 'opening'}
        checks = json.loads((folder / 'followup.json').read_text())
        for r in checks:
            if 'distinct_senders' in r:
                w = windows[r['case'], r['seed']]
                self.assertEqual(r['distinct_senders'], int(w['spoke']))
                at_zero = sum(n for t, _, n in r['reasons'] if t == 0)
                self.assertEqual(at_zero, int(w['spoke_at_zero']))

    def test_published_windows(self):
        def read(name):
            with (Path(__file__).parent / name).open() as f:
                return list(csv.DictReader(f))
        inventory = read('inventory.csv')
        windows = read('windows.csv')
        expected = []
        for row in inventory:
            key = row['pack'] + '/' + row['scenario']
            row.update(people=int(row['people']), gallery_s=int(row['gallery_s']))
            expected.extend((key, *p) for p in review.plan(row))
        self.assertEqual(expected, [(w['case'], w['window'], int(w['seed']), int(w['limit_s']))
                                    for w in windows])
        self.assertEqual(len(set(expected)), len(expected))
        self.assertEqual(sum(int(w['prefix_changes'] or 0) for w in windows), 0)
        self.assertEqual(sum(int(r['archive_undefined'] or 0) for r in inventory), 13)


if __name__ == '__main__':
    unittest.main()
