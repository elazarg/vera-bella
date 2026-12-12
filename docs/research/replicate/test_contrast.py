"""Small independent tests for the mean-matched diagnostic."""
import itertools
import unittest
from statistics import mean

from contrast import compare

MODEL = {"split": 2, "pooled": {"p": .435}, "models": {"small": {"p": .6}, "large": {"p": .426}}}


class Comparison(unittest.TestCase):
    def test_extremes_match_all_completions(self):
        rows = [(1, 1, 0, 0), (1, 2, 1, 1), (2, 3, 2, 0), (2, 4, 4, 3)]
        for per_date in (False, True):
            scores = []
            for a, b, c in itertools.product([0, 1], repeat=3):
                days = [[a], [1, b], [c, 0, 0], [1, 1, 1, 0]]
                p = [.6, .6, .426, .426]

                def average(values):
                    return mean(map(mean, values)) if per_date else mean(itertools.chain(*values))

                constant = average([[q] * len(day) for q, day in zip(p, days)])
                scores.append(average([[(q-y)**2 - (constant-y)**2 for y in day]
                                       for q, day in zip(p, days)]))
            low, high = compare(rows, MODEL, per_date)["all_indexed_bounds"]
            self.assertAlmostEqual(low, min(scores))
            self.assertAlmostEqual(high, max(scores))

    def test_one_group_has_no_assignment_benefit(self):
        rows = [(1, 1, 1, 0), (2, 2, 2, 2)]
        for per_date in (False, True):
            self.assertAlmostEqual(compare(rows, MODEL, per_date)["delta"], 0)


if __name__ == "__main__":
    unittest.main()
