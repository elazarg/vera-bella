"""Check that an external litter transfer contributes one defensible intake."""
from copy import deepcopy
import json
from pathlib import Path
import runpy
import unittest

ROOT = Path(__file__).resolve().parents[1]
REPORT = runpy.run_path(str(ROOT / "tools/aid-report"))
TRAINING = json.loads((ROOT / "docs/research/team-transfer.json").read_text())


class Transfer(unittest.TestCase):
    def test_synchronized_pair(self):
        self.assertEqual(REPORT["handover_time"](TRAINING), 31)

    def test_tracks_without_legacy_frames(self):
        replay = deepcopy(TRAINING)
        replay.pop("frames", None)
        self.assertEqual(REPORT["handover_time"](replay), 31)

    def test_exact_legacy_release(self):
        replay = deepcopy(TRAINING)
        for c in replay["care"]:
            c["release_s"] = 28
        replay.pop("frames2")
        replay["frames"] = [{"t": 28, "p": [[15.3, 43.8], [16.7, 43.8], [16, 43.8]]}]
        self.assertEqual(REPORT["handover_time"](replay), 28)

    def test_release_requires_adjacent_stationary_samples(self):
        for t in (30.4, 30.6):
            replay = deepcopy(TRAINING)
            replay["frames2"] = [f for f in replay["frames2"] if f["t"] != t]
            with self.assertRaises(ValueError):
                REPORT["handover_time"](replay)
        for t, dx in [(30.6, 1), (30.4, 12)]:
            replay = deepcopy(TRAINING)
            frame = next(f for f in replay["frames2"] if f["t"] == t)
            frame["p"].extend([0, dx, 0, 0, 0, 0])
            with self.assertRaises(ValueError):
                REPORT["handover_time"](replay)

    def test_unwitnessed_setdowns_are_rejected(self):
        for problem in ["alone", "duplicate", "unfinished", "different", "missed", "offsite", "timeout"]:
            with self.subTest(problem=problem):
                replay = deepcopy(TRAINING)
                pair = replay["care"]
                if problem == "alone":
                    pair.pop()
                elif problem == "duplicate":
                    pair[0]["carrier"] = pair[1]["carrier"]
                elif problem == "unfinished":
                    for item in pair:
                        item["release_s"] = None
                elif problem == "different":
                    pair[1]["patient"] = 99
                elif problem == "missed":
                    replay["frames"] = []
                    replay["frames2"] = []
                elif problem == "offsite":
                    replay["meta"]["objective"] = [0, 0]
                else:
                    replay["outcome"] = "TimeLimit"
                with self.assertRaises(ValueError):
                    REPORT["handover_time"](replay)

    def test_html_escapes_inline_data(self):
        title = "</script><p>example</p>"
        self.assertNotIn(title, REPORT["render"]({"title": title}))


if __name__ == "__main__":
    unittest.main()
