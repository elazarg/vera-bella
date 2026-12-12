import csv
from datetime import date
import json
from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).resolve().parent
s = runpy.run_path(str(HERE / 'register-study'))
flow = runpy.run_path(str(HERE / 'register-flow'))
STUDY = s['ROOT'] / s['STUDY']


class RegisterTest(unittest.TestCase):
    def setUp(self):
        self.rows = {date(1915, 1, 1): [0], date(1915, 2, 1): [10, 30, 31],
                     date(1915, 12, 1): [11], date(1916, 1, 1): [0],
                     date(1916, 10, 31): [1, 30, 31], date(1916, 11, 1): [9]}

    def test_later_outcomes_hidden(self):
        lock = s['freeze'](self.rows, 0)
        self.assertEqual(lock['split'], 2)
        self.assertEqual(lock['pooled']['p'], 0.75)
        for day, entries in self.rows.items():
            if s['phase'](day) != 'fit':
                self.rows[day] = [None] * len(entries)
        self.assertEqual(lock, s['freeze'](self.rows, 0))

    def test_unknown_and_date_weighting(self):
        self.rows[date(1916, 1, 1)] = [None]
        lock = s['freeze'](self.rows, 0)
        score = s['evaluate'](self.rows, lock)
        self.assertEqual(score['observed_dates'], 1)
        self.assertEqual(score['fraction_bounds'], [0.5, 0.75])
        self.assertEqual(score['within_deadline'], 2)
        with self.assertRaises(ValueError):
            flow['simulate'](self.rows, lock)

    def test_day_close_and_horizon(self):
        trace, totals = flow['simulate'](self.rows, s['freeze'](self.rows, 0))
        self.assertEqual(totals['episode_days']['observed'], 61)
        self.assertEqual(trace[0]['observed'], 0)
        self.assertEqual(trace[-1]['observed'], 0)
        self.assertEqual(trace[-2]['observed'], 2)
        self.assertEqual(trace[-31]['observed'], 3)
        self.assertEqual(flow['retention']([0, 1, 30, 31])[:2], [0.75, 0.5])

    def test_archived_forecast_and_report(self):
        with (STUDY/'calendar.csv').open() as f:
            calendar = list(csv.DictReader(f))
        self.assertEqual(len(calendar), 822)
        # Reconstruct the Brier scores from aggregate yes/no counts alone.
        lock = json.loads((STUDY/'forecast.json').read_text())
        rows = {date.fromisoformat(r['date']): [0]*int(r['within_30_days']) +
                [31]*(int(r['known']) - int(r['within_30_days'])) for r in calendar if r['phase'] == 'test'}
        actual = s['evaluate'](rows, lock)
        report = json.loads((STUDY/'results.json').read_text())
        for k in ('by_record', 'by_date', 'omit_month_delta'):
            self.assertEqual(report[k], actual[k])
        html = (STUDY/'report.html').read_text()
        data = json.loads(html.split('id="values">')[1].split('</script>')[0])
        self.assertEqual(data['scores'], report)
        with (STUDY/'flow.csv').open() as f:
            self.assertEqual(data['rows'], [[float(x) for x in row[1:]] for row in list(csv.reader(f))[1:]])


if __name__ == '__main__':
    unittest.main()
