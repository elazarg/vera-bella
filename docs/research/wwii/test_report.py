import json
from pathlib import Path
import unittest

from dependence import independent, score, tails
from report import verify_ledger

HERE=Path(__file__).resolve().parent


class ReportTests(unittest.TestCase):
    def test_dependence_preserves_expectation(self):
        # Two people moving together half of the time.
        a=tails(independent((0,0,2,0,0)))
        b=tails([.5,0,.5])
        self.assertEqual(a,[.75,.25])
        self.assertEqual(sum(a),sum(b))
        self.assertLess(score(a,1),score(b,1))
        self.assertLess(score(b,0),score(a,0))

    def test_fixed_individuals_and_bounds(self):
        self.assertEqual(tails(independent((2,0,0,0,3))),[1,1,1,0,0])
        for counts in [(12,3,7,6,1),(0,0,162,0,0),(0,2,0,0,0)]:
            mass=independent(counts)
            self.assertAlmostEqual(sum(mass),1.)
            self.assertEqual(len(mass),sum(counts)+1)
            self.assertAlmostEqual(sum(tails(mass)),sum(i*n/4 for i,n in enumerate(counts)))

    def test_censored_transfer(self):
        r=dict(end=9,trips=[[0,0,1,list(range(2,10)),10,10,12]],offshore=[],
               counts=[0,8,0,0],people=8,shore_person_s=sum(range(2,10)),berth_boat_s=0)
        verify_ledger(r)
        with self.assertRaises(AssertionError):
            verify_ledger(dict(r,counts=[0,0,8,0]))

    def test_seed_totals(self):
        r=json.loads((HERE/"results.json").read_text())
        for x in r["shore"]["conditions"]:
            self.assertEqual(sum(x["seed1_counts"]),1000)
            self.assertEqual(sum(x["mean_counts"]),1000)
            self.assertEqual(sum(x["offshore_distribution"].values()),64)
        for g in r["ground"]:
            self.assertEqual(g["ever"],g["returned"]+g["out_before_return"]+g["unresolved"])
            self.assertLessEqual(g["peak"],g["ever"])


if __name__=="__main__":
    unittest.main()
