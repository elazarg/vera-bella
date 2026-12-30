"""The opening map and paired links must remain tied to the named recordings."""
from copy import deepcopy
import json
import math
from pathlib import Path
import runpy
import tempfile
import unittest
import zipfile

guide = runpy.run_path(str(Path(__file__).with_name("build.py")))
entries = json.loads((guide["EXAMPLES"] / "starter.json").read_bytes())["entries"]


class GuideTest(unittest.TestCase):
    def test_archive_preserves_layout_and_rebuilds_cleanly(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "Source files"
            folder.mkdir()
            archive = Path(tmp) / "Review directory" / "Study.zip"
            page = folder / "index.html"
            page.write_text("Opening")
            detail = folder / "a" / "b.html"
            detail.parent.mkdir()
            detail.write_bytes(b"<!--GUIDE_HOME-->Vera Bella")
            guide["link_home"](detail, "../index.html")
            self.assertIn(b'href="../index.html"', detail.read_bytes())
            with self.assertRaisesRegex(ValueError, "home link marker"):
                guide["link_home"](detail, "index.html")
            guide["archive"](folder, archive)
            first = archive.read_bytes()
            page.touch()
            guide["archive"](folder, archive)
            self.assertEqual(first, archive.read_bytes())
            with zipfile.ZipFile(archive) as files:
                self.assertEqual(files.namelist(), ["Vera Bella/a/b.html", "Vera Bella/index.html"])
                self.assertEqual(files.read("Vera Bella/a/b.html"), detail.read_bytes())
                self.assertEqual(files.read("Vera Bella/index.html"), b"Opening")
            detail.unlink()
            guide["archive"](folder, archive)
            with zipfile.ZipFile(archive) as files:
                self.assertEqual(files.namelist(), ["Vera Bella/index.html"])

    def test_path_keys_include_the_first_change_after_the_cut(self):
        chart = guide["opening"](entries)
        first, second = chart["paths"]
        self.assertIsNone(first["death"])
        self.assertEqual(second["death"], 116)
        for path, expected in zip((first, second), (161, 115)):
            keys = path["keys"]
            distance = 0
            for (a, x, y), (b, u, v) in zip(keys, keys[1:]):
                self.assertLess(a, 240)
                distance += math.hypot(u-x, v-y) * min(1, (240-a)/(b-a))
            self.assertEqual(round(distance), expected)
        self.assertTrue(any(w == [110, 80, 110, 278, "Hedge"] for w in chart["walls"]))
        self.assertTrue(any(w == [110, 282, 110, 300, "Hedge"] for w in chart["walls"]))

    def test_no_unverified_pair(self):
        with self.assertRaisesRegex(ValueError, "same map"):
            guide["opening"](entries[1:])
        for changed in (dict(seed=6), dict(build="other"), dict(bytes=22)):
            with self.assertRaisesRegex(ValueError, "check the entry"):
                guide["read_entry"](dict(entries[0], **changed))

    def test_only_recorded_seeds_receive_replay_links(self):
        study = runpy.run_path(str(guide["MONT"] / "study.py"))
        cases = study["groups"]()
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp)
            n = guide["starter_study"](study, cases, entries, dest)
            self.assertEqual(n, 5)
            self.assertEqual([list(c["replays"]) for c in cases], [["1","2","3"],["16","20"]])
            self.assertEqual([len(c["experiment"]["seeds"]) for c in cases], [4,24])
            for name in ("events.csv", "summary.csv"):
                self.assertEqual((dest / name).read_bytes(), (guide["MONT"] / name).read_bytes())
            self.assertTrue(all(r["starter"] for c in cases for r in c["replays"].values()))
            with self.assertRaisesRegex(ValueError, "distinct"):
                guide["starter_study"](study, cases, entries + entries, dest)
            mismatched = deepcopy(cases)
            mismatched[0]["experiment"]["pack_hash"] = "wrong"
            with self.assertRaisesRegex(ValueError, "different trial"):
                guide["starter_study"](study, mismatched, entries, dest)


if __name__ == "__main__":
    unittest.main()
