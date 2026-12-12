"""Offline fixtures for tools/roster-depth. Run with python3 -I tools/test_roster_depth.py."""

from copy import deepcopy
import gzip
import io
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest


tool = runpy.run_path(str(Path(__file__).with_name("roster-depth")))
summarize = tool["summarize"]
UNITS = [
    dict(side=0, members=[0], parent=1, echelon="B"),
    dict(side=0, members=[], parent=-1, echelon="A"),
    dict(side=0, members=[1], parent=0, echelon="B"),
    dict(side=0, members=[2], parent=-1, echelon="A"),
    dict(side=1, members=[3], parent=-1, echelon="A"),
]
PEOPLE = [dict(side=u["side"], unit=k) for k, u in enumerate(UNITS) for _ in u["members"]]


class Trees(unittest.TestCase):
    def test_non_ordered_forest_with_empty_root_and_repeated_label(self):
        a, b = summarize(UNITS, PEOPLE)["sides"]
        self.assertEqual((a["roots"], a["levels"], a["largest_tree_people"]), (2, 3, 2))
        self.assertEqual(a["same_label_edges"], 1)
        self.assertEqual((b["roots"], b["levels"], b["people"]), (1, 1, 1))

    def test_missing_metadata_is_unknown_and_mixed_fields_fail(self):
        units = [dict(side=u["side"], members=u["members"]) for u in UNITS]
        result = summarize(units, PEOPLE)
        self.assertFalse(result["hierarchy"])
        self.assertNotIn("levels", result["sides"][0])
        units[0]["parent"] = 1
        with self.assertRaisesRegex(ValueError, "missing echelon"):
            summarize(units, PEOPLE)

    def test_bad_edges(self):
        for parent, reason in [(0, "cycle"), (2, "cycle"), (10, "invalid parent"),
                               (-2, "invalid parent"), (False, "invalid parent"), (4, "parent side")]:
            with self.subTest(parent=parent), self.assertRaisesRegex(ValueError, reason):
                units = deepcopy(UNITS)
                units[0]["parent"] = parent
                summarize(units, PEOPLE)

    def test_bad_membership(self):
        for members, reason in [([0, 0], "duplicate"), ([], "omitted"), ([-1], "index"),
                                ([1], "disagree"), ([False], "index")]:
            with self.subTest(members=members), self.assertRaisesRegex(ValueError, reason):
                summarize([dict(UNITS[0], members=members), *UNITS[1:]], PEOPLE)
        with self.assertRaisesRegex(ValueError, "member side"):
            summarize(UNITS, [dict(PEOPLE[0], side=1), *PEOPLE[1:]])

    def test_bounded_prefix(self):
        block = tool["BLOCK"]
        start = b'{"units":[],"persons":[]'
        source = io.BytesIO(start.ljust(block - 2) + b',"frames":[' + b' ' * (block * 20))
        header, _ = tool["read_header"](source)
        self.assertEqual(header["units"], [])
        self.assertEqual(source.tell(), 2 * block)

    def test_manifest_parts_override_raw_file(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            index = root / "index.json"
            meta = dict(scenario="demo", build="fixture", seed=1)
            data = json.dumps(dict(meta=meta, units=UNITS, persons=PEOPLE, frames=[]),
                              separators=(",", ":")).encode()
            encoded = gzip.compress(data)
            entry = dict(meta, section="history", file="old", parts=["one", "two"],
                         transfer_bytes=len(encoded), bytes=len(data), sides=[dict(strength=n) for n in (3, 1)])
            (root / "old").write_bytes(b"stale")
            (root / "one").write_bytes(encoded[:1])
            (root / "two").write_bytes(encoded[1:])
            index.write_text(json.dumps(dict(entries=[entry])))
            self.assertEqual(tool["audit"](index)["records"][0]["people"], 4)
            entry["sides"][0]["strength"] = 4
            index.write_text(json.dumps(dict(entries=[entry])))
            with self.assertRaisesRegex(ValueError, "strength mismatch"):
                tool["audit"](index)
            entry["build"] = "different"
            with self.assertRaisesRegex(ValueError, "build mismatch"):
                tool["header"](root, entry)
            entry["parts"] = ["../invalid"]
            with self.assertRaisesRegex(ValueError, "outside"):
                tool["header"](root, entry)


if __name__ == "__main__":
    unittest.main()
