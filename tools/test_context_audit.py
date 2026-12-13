"""Offline checks for sample overlap and the historical precipitation analysis."""
from datetime import date
import json
from pathlib import Path
import runpy
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
CTX = ROOT/"docs/research/context"
audit = runpy.run_path(str(ROOT/"tools/context-audit"))
sys.path.insert(0, str(CTX/"climate"))
import weather


class Design(unittest.TestCase):
    def counts(self, links):
        rows = {str(i):dict(period=p, theatre=t) for i,(p,t) in enumerate(links)}
        return audit["crossing"](rows,"period","theatre")

    def test_duplicates_do_not_create_contrasts(self):
        result = self.counts(["ac", "ac", "ad", "bc", "xy"])
        self.assertEqual(result["occupied"], 4)
        self.assertEqual(result["independent_interaction_contrasts"], 0)
        self.assertEqual(len(result["components"]), 2)
        self.assertFalse(any(c["estimable_if_removed"] for c in result["cells"]))

    def test_longer_cycle_without_rectangle(self):
        result = self.counts(["ax","ay","by","bz","cz","cx","cw"])
        self.assertEqual(result["rectangles"], [])
        self.assertEqual(result["independent_interaction_contrasts"], 1)
        self.assertEqual(sum(c["estimable_if_removed"] for c in result["cells"]),6)

    def test_scale_variants_stay_together(self):
        rows = {"a":dict(period="p", scales=["small","big"], fit=True),
                "b":dict(period="q", scales=["small"], fit=False)}
        results = audit["folds"](rows,"scale")
        self.assertEqual(results["big"]["train"],["b"])
        self.assertEqual(results["small"]["train"],[])
        self.assertEqual(audit["crossing"](rows,"period","scale")["excluded_ambiguous_scale"],["a"])

    def test_partitions(self):
        r = json.loads((CTX/"design.json").read_text())
        universe = set(r["families"])
        for axis, groups in r["folds"].items():
            for key,group in groups.items():
                train, test = set(group["train"]), set(group["test"])
                self.assertEqual(train | test, universe)
                self.assertFalse(train & test)
                self.assertEqual(test,{k for k,v in r["families"].items() if
                                      (key in v["scales"] if axis=="scale" else key==v[axis])})


    def test_offline_report_matches_roster(self):
        html = (CTX/"report.html").read_text()
        rows = json.loads(html.split('id="records" type="application/json">')[1].split("</script>")[0])
        expected = json.loads((CTX/"design.json").read_text())["families"]
        self.assertEqual(len(rows), len(expected))
        for row in rows:
            source = expected[row["family"]]
            self.assertEqual([row.pop("scale")], source["scales"])
            self.assertTrue(all(v == source[k] for k,v in row.items()))

    def test_archived_cost_folds(self):
        cost = runpy.run_path(str(CTX/"cost/analyze.py"))
        saved = json.loads((CTX/"cost/results.json").read_text())
        for group in ("pack", "family"):
            rows = saved["records"]
            self.assertEqual(cost["compare"](rows, group), saved["comparisons"][group])
            for level in set(r[group] for r in rows):
                train = {r["family"] for r in rows if r[group] != level}
                self.assertFalse(train & {r["family"] for r in rows if r[group] == level})


class Weather(unittest.TestCase):
    def test_adjacent_only(self):
        data={date(1972,2,d):1 for d in (27,29)}
        data[date(1972,3,1)]=0
        data[date(1971,12,31)]=data[date(1972,1,1)]=1
        pairs,_=weather.annual(data,1972)
        self.assertEqual(pairs,[(0,1,0)])

    def test_record_flags(self):
        for v,m,q in [(-9999," "," "), (0,"P"," "), (15," ","Q")]:
            self.assertIsNone(weather.obs(v,m,q))
        self.assertEqual(weather.obs(0,"T"," "),0)
        self.assertEqual(weather.obs(9," "," "),0)
        self.assertEqual(weather.obs(10," "," "),1)

    def test_exclude_target_region_and_period(self):
        records = {(s,y):[y] for s in weather.REGIONS for y in weather.TRAIN}
        donors = weather.donors(records,"IS000004640",1944)
        self.assertEqual(set(donors),set(weather.REGIONS.values())-{"Middle East"})
        self.assertTrue(all(x==[1907.5] for x in donors.values()))
        records["SW000002196",1916]=[1916]
        with self.assertRaises(ValueError):
            weather.donors(records,"IS000004640",1944)

    def test_shared_structure(self):
        for q in (0.1,0.4,0.9):
            for persistence in (0,.6,1):
                inputs = [q]*4+[persistence]
                dry=weather.forecast(inputs,inputs,0,0)
                wet=weather.forecast(inputs,inputs,0,1)
                for a,b in zip(dry,wet):
                    self.assertAlmostEqual((1-q)*a+q*b,q)
                    self.assertTrue(0<=a<=b<=1)


if __name__ == "__main__":
    unittest.main()
