"""No builds or simulation jobs. Exercise the aggregation with miniature rosters."""
import runpy
import unittest
from pathlib import Path


code = runpy.run_path(str(Path(__file__).with_name("coverage")))
summarize, scale = code["summarize"], code["scale"]


def roster(name, n, classes):
    return dict(pack="example", scenario=name, section="history", wip=False, roles=2,
                people=n+3, largest_side=n, units=1, classes=classes)


def check(name, family, fit=False, group="history"):
    return dict(case="example/" + name, family=family, family_fit=fit, group=group)


class CoverageTest(unittest.TestCase):
    def test_boundaries_and_crossing_family(self):
        self.assertEqual([scale(n) for n in [50, 51, 200, 201, 500, 501]],
                         ["1-50", "51-200", "51-200", "201-500", "201-500", "501+"])
        rows = [roster("a", 50, ["x", "x"]), roster("b", 501, ["y"]), roster("c", 72, ["x"])]
        checks = [check("a", "one"), check("a", "one"), check("b", "one"), check("c", "two", True)]
        result = summarize(rows, checks)
        self.assertEqual(result["non_drill_panel_families"], 2)
        self.assertEqual(len(result["scenarios"]), 3)
        self.assertEqual(result["scale_folds"]["1-50"]["other_families"], 1)
        self.assertEqual(result["scale_folds"]["501+"]["other_families"], 1)
        self.assertEqual(result["no_fit_but_class_overlap"], 1)
        self.assertEqual(result["categories_new_to_fitted_groups"], 1)
        self.assertEqual(result["category_folds"][-1]["other_families"], 0)

    def test_exercise_can_share_category_but_never_votes(self):
        rows = [roster("a", 40, ["x"]), roster("b", 1, ["x", "y"])]
        result = summarize(rows, [check("a", "one"), check("b", "test", True, "drill")])
        self.assertEqual(result["no_fit_but_class_overlap"], 1)
        self.assertEqual(result["non_drill_panel_families"], 1)
        self.assertEqual(result["categories"], 1)

    def test_broken_inventory(self):
        with self.assertRaises(ValueError):
            scale(0)
        a = roster("a", 2, [])
        for rows in [[], [a], [a, a]]:
            with self.assertRaises(ValueError):
                summarize(rows, [check("missing", "family")])


if __name__ == "__main__":
    unittest.main()
