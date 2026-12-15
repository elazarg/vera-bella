"""Source timing and audit checks, with no simulations or network access."""
import importlib.util
import json
from pathlib import Path
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
NOTES = ROOT / 'docs/research/chronology'
spec = importlib.util.spec_from_file_location('chronology_study', NOTES / 'study.py')
study = importlib.util.module_from_spec(spec)
spec.loader.exec_module(study)


def evidence():
    return json.loads((NOTES / 'evidence.json').read_text())


class ChronologyTest(unittest.TestCase):
    def test_boundary_and_incomplete_group(self):
        self.assertFalse(study.before(60., 60.))
        self.assertTrue(study.before(59.9, 60.))
        self.assertFalse(study.before(None, 90.))
        self.assertIsNone(study.half([0., None, None]))
        self.assertEqual(study.half([60., None, 3., None]), 60.)
        self.assertEqual(study.half([1., 0., None]), 1.)

    def test_setup_at_both_bridges(self):
        path = ROOT / 'data/eras/1944-british/scenarios/benouville-canal-bridge.toml'
        forces = tomllib.loads(path.read_text())['force']
        for time, names in study.LANDINGS.values():
            for name in names:
                self.assertEqual([f.get('arrive_s', 0) for f in forces if f['name'] == name],
                                 [time], name)

    def test_a_future_task_is_not_an_arrival(self):
        for name in ('flers-d1-1916', 'flers-d1-notank-1916'):
            path = ROOT / f'data/eras/1916/scenarios/{name}.toml'
            followers, = [f for f in tomllib.loads(path.read_text())['force']
                          if f.get('name') == study.FOLLOWERS['6th KOYLI'][1][0]]
            self.assertNotIn('arrive_s', followers)
            self.assertNotIn('arrive_on', followers)
            self.assertIn(900, [o.get('at_s') for o in followers['orders']])

    def test_receipt_and_wound_are_one_person(self):
        data = evidence()
        runs = [r for r in data['runs'] if r['case'] == study.BRIDGE and r['seed'] == 2]
        original, revised = [next(dict(zip(study.COLUMNS, p))
                                  for p in r['groups']['Third landing'] if p[0] == 64)
                             for r in runs]
        self.assertEqual((original['received'], original['wounded']), (0.5, 2.5))
        self.assertEqual(study.summarize([original], 90)['early_any_event'], 1)
        self.assertEqual(study.summarize([revised], 90)['early_any_event'], 0)
        self.assertEqual(revised['received'], 90.5)
        self.assertIsNone(revised['wounded'])

    def test_reject_bad_timing_missing_people_and_missing_seeds(self):
        for field, bad in [('entered', 0), ('received', 59.9), ('m10', 12), ('m50', 938)]:
            d = evidence()
            d['runs'][1]['groups']['Second landing'][0][study.COLUMNS.index(field)] = bad
            with self.assertRaises(ValueError):
                study.check(d)
        d = evidence()
        d['runs'][-1]['groups']['Following body'].pop()
        with self.assertRaisesRegex(ValueError, 'roster change'):
            study.check(d)
        with self.assertRaisesRegex(ValueError, 'incomplete study'):
            study.check(dict(d, runs=d['runs'][:-1]))
        with self.assertRaisesRegex(ValueError, 'ambiguous'):
            study.select([dict(root=0, unit='A'), dict(root=1, unit='A')], ['A'])

    def test_archived_windows_rebuild(self):
        d = evidence()
        summaries = study.check(d)
        self.assertEqual(len(summaries), 60)
        flights = [r for r in summaries if r['group'] in ('Second landing', 'Third landing')]
        self.assertEqual([sum(r['early_any_event'] for r in flights if r['version'] == v)
                          for v in ['old', 'new']], [216, 0])
        self.assertEqual(sum(r['m10'] for r in flights if r['version'] == 'new'), 206)
        self.assertTrue(all(not r['covered'] for r in summaries if r['group'].startswith('Party')))
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp)
            study.publish(d, dest)
            for name in ['summary.csv', 'evidence.json']:
                self.assertEqual((dest / name).read_bytes(), (NOTES / name).read_bytes())
            self.assertNotIn('__EVIDENCE__', (dest/'report.html').read_text())


if __name__ == '__main__':
    unittest.main()
