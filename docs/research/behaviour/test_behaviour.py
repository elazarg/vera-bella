import json
from pathlib import Path
import tomllib
import unittest

from local_onset import examples, fit, predict as predict_onset, features
from inventory import inventory, validate
from observations import communication, diary
from study import forecast, run, predict_fold, CONDITIONS
from transitions import Spell, estimate, predict

HERE = Path(__file__).resolve().parent


class LocalTests(unittest.TestCase):
    def test_prediction_boundary_and_delay(self):
        positions = [(x, 0) for x in range(12)]
        times = [16, 8, 9] + [30]*9
        rows = list(examples(times, positions, 0))
        self.assertEqual(rows[0], (0, 0, 0, 0, 0))
        self.assertEqual(rows[1], (1, 1/11, 0.5-1/11, -1/11, 1))
        self.assertEqual(list(examples(times, positions, 8))[1], (1, 0, 0, 0, 1))
        # Changing the next peer onset cannot change a current predictor.
        times[2] = 20
        self.assertEqual(list(examples(times, positions, 0))[1], rows[1])
        self.assertEqual(sum(r[-1] for r in rows), 12)

    def test_local_coefficient_can_be_negative(self):
        early = features((1, 0.5, 0.5, 0, 0), "near")
        late = features((1, 0.5, -0.5, 0, 1), "near")
        w = fit([(early, 0), (late, 1)]*5)
        self.assertLess(predict_onset(w, early), 0.5)
        self.assertGreater(predict_onset(w, late), 0.5)
        self.assertAlmostEqual(predict_onset(w, early)+predict_onset(w, late), 1)


class BehaviourTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = json.loads((HERE/"results.json").read_text())
        cls.times = {(i, c): t for c in CONDITIONS
                     for i, t in enumerate(cls.result["onset_frames"][c], 1)}

    def test_registered_analysis_replays_from_order_statistics(self):
        self.assertEqual(run(self.times), self.result)

    def test_pair_exclusion(self):
        # Change only the test group's partner. Its forecast must stay fixed.
        row = {(i, c): i for i, c in self.times}
        a = predict_fold([row], 1, "individual")
        row[1,"group"] = 12
        self.assertEqual(predict_fold([row], 1, "individual"), a)
        with self.assertRaises(ValueError):
            run({k:v for k, v in self.times.items() if k != (1,"group")})

    def test_marginals_same_joint_differs(self):
        p, independent, session = forecast([(True,0),(True,12)], 1.)
        self.assertEqual(p, .5)
        self.assertLess(independent[-1], session[-1])
        for tails in independent, session:
            self.assertAlmostEqual(sum(tails), p*12)

    def test_bounds_and_sensitivity(self):
        for shift in (-1, 1):
            r = run({k:[t+shift for t in v] for k,v in self.times.items()})
            for key in ("individual_contrast","collective_contrast"):
                self.assertAlmostEqual(r[key]["mean_delta"], self.result[key]["mean_delta"])

    def test_clocks_reproduce_observed_cdf_without_pooling(self):
        spells = [Spell(str(i), c, str(j), c, t, "move")
                  for (i,c), a in self.times.items() for j,t in enumerate(a)]
        counts = estimate(spells, ["move"], held_out=["1"])
        for c in CONDITIONS:
            observed = [s.intervals for s in spells if s.context == c and s.family != "1"]
            for step in predict(counts, c):
                self.assertAlmostEqual(step["cumulative"]["move"],
                                       sum(x <= step["interval"] for x in observed)/len(observed))

    def test_competing_censored_and_missing(self):
        spells = [Spell("one", "a", str(i), "first", t, e)
                  for i, (t,e) in enumerate([(1,"resume"), (1,None), (0,None), (2,"change")])]
        counts = estimate(spells, ["resume","change"])
        first, second = predict(counts, "a")
        self.assertEqual(first["at_risk"], 3)
        self.assertEqual(second["at_risk"], 1)
        self.assertEqual(first["conditional"]["stay"], 2/3)
        self.assertAlmostEqual(second["cumulative"]["change"], 2/3)
        self.assertAlmostEqual(sum(second["cumulative"].values())+second["remaining"],1.)
        with self.assertRaises(ValueError):
            estimate(spells + [spells[0]], ["resume","change"])

    def test_peer_context_pooling_and_no_extrapolation(self):
        counts = estimate([Spell("x","a","a","1",1,None),
                           Spell("y","b","b","1",1,"resume")], ["resume"])
        self.assertEqual(next(predict(counts,"a",parent_weight=1))["remaining"],.5)
        with self.assertRaises(ValueError):
            list(predict(counts,"new",parent_weight=1))

    def test_receipts_are_not_decisions(self):
        trace = {"schema_version":3, "msgs":[{"id":1,"order":None},{"id":2,"order":None}],
                 "trace":[[0,"adopt",5,-1,100,"initial"],[1,"recv",5,1,0,"a"],
                          [2,"recv",5,2,0,"a"],[2,"recv",6,2,0,"o"]]}
        obs = communication(trace)
        self.assertEqual(obs["distinct_recipients"],1)
        self.assertEqual(obs["addressed_receipt_pairs"],2)
        self.assertEqual(obs["linked_receipt_adoption_pairs"],0)
        self.assertEqual(diary()["possible_positive_days"],[19,26])

    def test_registry_and_git_snapshot(self):
        self.assertEqual(inventory(),json.loads((HERE/"inventory.json").read_text()))
        r = tomllib.loads((HERE/"registry.toml").read_text())
        r["process"]["start"]["context"] = "Historical simulation"
        with self.assertRaises(ValueError):
            validate(r)
        r = tomllib.loads((HERE/"registry.toml").read_text())
        r["process"]["authority"]["study"] = "bode2015"
        with self.assertRaises(ValueError):
            validate(r)
        r = tomllib.loads((HERE/"registry.toml").read_text())
        r["studies"]["bode2015"]["people_per_session"] = 300
        with self.assertRaises(ValueError):
            validate(r)


if __name__ == "__main__":
    unittest.main()
