"""Regression checks for the two independent observers and the paired clock."""
import csv
from copy import deepcopy
import gzip
import json
import unittest

import study


class Positions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.before, cls.after = (
            json.loads(gzip.decompress((study.HERE / (name+".json.gz")).read_bytes()))
            for name in ("before", "after")
        )

    def test_archived_traces_reconcile_with_full_precision_travel(self):
        table, views = study.compare(self.before, self.after)
        with (study.HERE / "positions.csv").open(encoding="utf-8") as f:
            self.assertEqual(list(csv.DictReader(f)), [{k:str(v) for k,v in row.items()} for row in table])
        self.assertEqual(len(views), len(study.SEEDS))
        for pair in views:
            for run in pair:
                self.assertEqual([run["samples"][k]["t"] for k in (0,-1)], [300,1800])
        self.assertEqual(sum(r["inside_cover"] for r in table if r["series"] == "before"), 39)
        self.assertEqual(sum(r["inside_cover"] for r in table if r["series"] == "after"), 0)
        self.assertEqual(views[3][0]["summary"]["m_with_inside_goal"], 96.073)

    def test_pair_requires_same_build_pack_order_and_options_except_the_switch(self):
        row = self.after[0]
        for change in (dict(pack_hash="other"), dict(build="old"),
                       dict(options=dict(row["options"], seed=10)),
                       dict(options=dict(row["options"], doctrine_on="")),
                       dict(options=dict(row["options"], lod=not row["options"]["lod"]))):
            with self.subTest(change=change), self.assertRaises(ValueError):
                study.compare(self.before, [{**row, **change}, *self.after[1:]])

    def test_motion_is_checked_against_the_independent_observer(self):
        row = deepcopy(self.before[3])
        row["travel"]["path_m"] += .1
        with self.assertRaisesRegex(ValueError, "travel"):
            study.measure(row)
        row = deepcopy(self.before[3])
        row["motion"]["samples"][-1]["pos"] = [690,440]
        with self.assertRaisesRegex(ValueError, "different movement"):
            study.measure(row)
        self.assertFalse(study.inside([680,440]))
        self.assertFalse(study.inside([700,445]))
        self.assertTrue(study.inside([700,444.99]))
        self.assertFalse(study.inside([650,444]))

    def test_the_driver_and_commander_share_a_tank_while_the_old_mark_persists(self):
        samples = self.before[3]["driver"]
        self.assertEqual(len(samples), 30)
        self.assertTrue(all(r["leader"] == 164 and r["shared_platform"] == 3 for _,r in samples))
        rows = [r for t,r in samples if t >= 300]
        self.assertEqual(len(rows), 26)
        for field, expected in (("actual_gap_m",1.32), ("mark_s",60), ("error_m",197.53)):
            self.assertEqual({r[field] for r in rows}, {expected})
