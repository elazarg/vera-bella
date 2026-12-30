"""The shipped menu is a verifiable selection of real recordings."""
import gzip
import json
import math
from pathlib import Path
import runpy
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parent
BUILDER = runpy.run_path(str(TOOLS / "starter-gallery"))
ROOT = BUILDER["EXAMPLES"]
MANIFEST = json.loads((ROOT / "starter.json").read_bytes())


class StarterGalleryTest(unittest.TestCase):
    def test_selection_and_guides_in_sync(self):
        rows = MANIFEST["entries"]
        self.assertEqual(len(rows), len({row["file"] for row in rows}))
        self.assertEqual(MANIFEST["featured"], rows[0]["file"])
        self.assertEqual(MANIFEST["total_bytes"], sum(row["bytes"] for row in rows))
        selection = BUILDER["SELECTION"]
        self.assertEqual(rows[len(selection):], list(BUILDER["exercises"]()))
        for row, (pack, stem, limit, (notes, cue, *chapters)) in zip(rows, selection):
            with self.subTest(stem=stem):
                self.assertEqual(row["pack"]["id"], pack)
                self.assertEqual(row["file"], f"recordings/{stem}.json.gz")
                self.assertEqual(row["opening"], dict(cue, chapters=chapters))
                self.assertEqual(row["look_for"], notes)
                self.assertEqual(row["options"]["time_limit_s"], limit)

    def test_provenance_and_cues(self):
        shots = 0
        for row in MANIFEST["entries"]:
            with self.subTest(file=row["file"]):
                payload = (ROOT / row["file"]).read_bytes()
                if row.get("parts"):
                    self.assertEqual(row["parts"], [row["file"]])
                    self.assertEqual(row["transfer_bytes"], len(payload))
                    self.assertEqual(payload[:4], b"\x1f\x8b\x08\x00")
                    self.assertEqual(payload[4:8], bytes(4))  # no local modification time
                    payload = gzip.decompress(payload)
                self.assertEqual(row["bytes"], len(payload))
                doc = json.loads(payload)
                meta = doc["meta"]
                for key in ("scenario", "seed", "build"):
                    self.assertEqual(row[key], meta[key])
                self.assertEqual(row["pack"], dict(id=meta["pack"], hash=meta["pack_hash"]))
                if "options" in row:
                    self.assertEqual(row["options"], meta["options"])
                self.assertEqual(row["outcome"], doc["outcome"])
                self.assertEqual(row["duration_s"], doc["duration"])
                opening = row.get("opening")
                if opening:
                    if "field" in opening:
                        shots += 1
                        self.check_field_shot(opening, doc)
                    for cue in (opening, *opening.get("chapters", [])):
                        self.assertTrue(0 <= cue["time_s"] < doc["duration"])
                        for subject in ("veh", "followVeh"):
                            if subject in cue:
                                self.assertIn(cue[subject], range(len(doc["platforms"])))
                        for subject in ("follow", "path", "trace", "sel"):
                            if subject in cue:
                                self.assertIn(cue[subject], range(len(doc["persons"])))
        self.assertEqual(shots, 12)

    def check_field_shot(self, opening, doc):
        shot = opening["field"]
        self.assertNotEqual("person" in shot, "vehicle" in shot)
        person = "person" in shot
        subject = shot["person" if person else "vehicle"]
        self.assertIs(type(subject), int)
        self.assertIn(subject, range(len(doc["persons" if person else "platforms"])))
        # A roster entry can exist before its first recorded position.
        start = opening["time_s"]
        if person:
            self.assertTrue(any(subject in f["p"][::6] for f in doc["frames2"] if f["t"] <= start))
        else:
            self.assertTrue(any(p[0] <= start and len(p) >= 1 + 5 * (subject + 1)
                                for p in doc["ptrack"]))
        keys = shot["keys"]
        self.assertIsInstance(keys, list)
        self.assertGreaterEqual(len(keys), 2)
        previous = None
        for key in keys:
            with self.subTest(key=key):
                self.assertIsInstance(key, list)
                self.assertEqual(len(key), 7)
                self.assertTrue(all(type(x) in (int, float) and math.isfinite(x) for x in key))
                time, distance, _, pitch = key[:4]
                if previous is None:
                    self.assertEqual(time, start)
                else:
                    self.assertGreater(time, previous)
                self.assertLessEqual(time, doc["duration"])
                self.assertGreaterEqual(distance, 30)
                self.assertTrue(45 <= pitch <= 90)
                previous = time

    def test_montcornet_chapter_follows_the_recorded_vehicle(self):
        row = next(e for e in MANIFEST["entries"] if e["scenario"] == "montcornet")
        replay = json.loads(gzip.decompress((ROOT / row["file"]).read_bytes()))
        cue = row["opening"]["chapters"][0]
        self.assertEqual(cue["veh"], cue["followVeh"])
        self.assertEqual(replay["platforms"][cue["veh"]]["name"], "2e Cie 2")
        events = [event for event in replay["events2"] if "2e Cie 2" in event[4]]
        self.assertTrue(any(t == 303.5 and "perforated" in text for t, *_, text in events))
        self.assertTrue(any(t == 315.9 and "knocked out" in text for t, *_, text in events))

    def test_offline_mixed_export_retains_each_build(self):
        export = runpy.run_path(str(TOOLS / "viewer-offline"))["export"]
        first, second, third = MANIFEST["entries"][:3]
        exercise = MANIFEST["entries"][-1]
        with patch.dict(export.__globals__, document=lambda m, files: m):
            pair = export(MANIFEST, first, second, source_dir=ROOT)
            self.assertEqual(pair["build"], first["build"])
            self.assertEqual(pair["pack"], first["pack"])
            mixed = export(MANIFEST, first, third, exercise, source_dir=ROOT)
            self.assertNotIn("build", mixed)
            self.assertNotIn("pack", mixed)
            self.assertEqual([r["build"] for r in mixed["entries"]],
                             [r["build"] for r in (first, third, exercise)])


if __name__ == "__main__":
    unittest.main()
