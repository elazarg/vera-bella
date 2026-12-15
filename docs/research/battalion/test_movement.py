"""Small ledger mutations independent of a particular engine run."""
import unittest

from study import audit_journey


def example():
    # Two empty crossings and a short wait. Each point is one 10 s tick apart.
    steps = list(range(52)) + [51] + list(reversed(range(51)))
    track = [[i*10, 1400 - 1000*n/51, 500 + 50*n/51] for i, n in enumerate(steps)]
    return dict(step=10, loan={'crew': 9, 'from': 2, 'to': 0},
                duties=[dict(crew=9, transferTo=0, start=0, turn=510, end=510),
                        dict(crew=9, transferTo=2, start=520, turn=1030, end=1030)],
                journey=dict(crew=9, speed_mps=2, positions=track,
                             sites=[[400, 550], [850, 400], [1400, 500], [1120, 1300]],
                             legs=[dict(duty=0, start=0, to=0, stopped=509.4),
                                   dict(duty=1, start=520, to=2, stopped=1030)]))


class Movement(unittest.TestCase):
    def test_custody_on_first_desk_tick(self):
        r = example()
        self.assertEqual(audit_journey(r), {0, 1})
        for stop in [None, 500, 510.1]:
            r['journey']['legs'][0]['stopped'] = stop
            with self.assertRaisesRegex(ValueError, 'first desk tick'):
                audit_journey(r)

    def test_complete_continuous_track_required(self):
        r = example()
        points = r['journey']['positions']
        points[4][1] += 1
        with self.assertRaisesRegex(ValueError, 'jumped'):
            audit_journey(r)
        points.pop(4)
        with self.assertRaisesRegex(ValueError, 'discontinuous'):
            audit_journey(r)

    def test_same_crew_must_return(self):
        r = example()
        r['duties'][1]['crew'] = 3
        with self.assertRaisesRegex(ValueError, 'missing crossing'):
            audit_journey(r)
        r = example()
        r['journey']['legs'][1]['to'] = 0
        with self.assertRaisesRegex(ValueError, 'wrong leg'):
            audit_journey(r)
