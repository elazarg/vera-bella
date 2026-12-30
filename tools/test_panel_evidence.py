"""Recalculate the Montcornet evidence and check the offline report."""
from pathlib import Path
import collections
import json
import runpy
import tempfile
import unittest

import panel_evidence as report

TOOLS = Path(__file__).resolve().parent
PARSE = runpy.run_path(str(TOOLS / "panel"))["parse_validate"]
ARCHIVE = TOOLS.parent / "docs/research/montcornet"
FIRST = (ARCHIVE / "seeds-1-4.txt").read_text(encoding="utf-8")
LATER = (ARCHIVE / "seeds-5-28.txt").read_text(encoding="utf-8")


def read(text):
    return list(report.read_experiments(text, PARSE, "test"))


class EvidenceTests(unittest.TestCase):
    def test_preserve_reference_window_and_separate_seed_groups(self):
        first, later = read(FIRST + LATER)
        for batch, start, count in [(first, 1, 4), (later, 5, 24)]:
            exp = batch["experiment"]
            self.assertEqual((exp["pack"], exp["pack_hash"]), ("1940-france", "75d88b52e41a5b3c"))
            self.assertEqual(exp["reference_limit_s"], 2400)
            self.assertEqual([r["seed"] for r in exp["seeds"]], list(map(str, range(start, start+count))))
            self.assertTrue(all(r["duration_s"] == 2400 and r["observation"] == "deadline"
                                for r in exp["seeds"]))
            self.assertEqual(len(batch["bands"]), 5)
            self.assertEqual([b["evidence"]["band"] for b in batch["bands"]], list(range(5)))
            self.assertTrue(all(b["role"] == "held_out" for b in batch["bands"]))
        self.assertEqual([b["value"] for b in first["bands"][:4]], [1, 1, 1.25, 2.5])
        self.assertEqual([b["value"] for b in later["bands"][:4]], [22/24, 1, 2, 49/24])
        losses = later["bands"][2]["evidence"]["seeds"]
        self.assertEqual(collections.Counter(r["value"] for r in losses),
                         {0: 7, 1: 4, 2: 6, 3: 2, 4: 1, 5: 3, 7: 1})
        for batch, observations, missing in ((first, 6, 1), (later, 69, 7)):
            ranges = batch["bands"][4]
            self.assertEqual(ranges["observations"], observations)
            self.assertEqual(sum(r["value"] is None for r in ranges["evidence"]["seeds"]), missing)
            self.assertNotIn("samples", ranges)

    def test_report_rejects_a_corrupted_seed_or_pooled_quantile(self):
        lines = FIRST.splitlines()
        i = next(i for i,s in enumerate(lines) if s.startswith("#evidence-json ") and '"metric":"event_value"' in s)
        entry = json.loads(lines[i].split(" ", 1)[1])
        entry["seeds"][0]["value"] += 3
        lines[i] = "#evidence-json " + json.dumps(entry)
        with self.assertRaisesRegex(ValueError, "quantile differs"):
            read("\n".join(lines))
        with self.assertRaisesRegex(ValueError, "pooled quantile"):
            read(FIRST.replace("121.01399993896484 quantile", "120.0 quantile"))

    def test_older_pooled_report_and_invalid_metadata(self):
        old = "\n".join(line for line in FIRST.splitlines() if not line.startswith("#evidence-json "))
        batch, = read(old)
        self.assertTrue(all("evidence" not in b for b in batch["bands"]))
        self.assertEqual([b["value"] for b in batch["bands"]][:4], [1, 1, 1.25, 2.5])
        with self.assertRaisesRegex(ValueError, "inconsistent pooled"):
            read(old.replace("1.25 ratio", "1.5 ratio"))
        with self.assertRaisesRegex(ValueError, "incomplete statistic"):
            read("\n".join(line for line in old.splitlines() if not line.startswith("#stat ")))
        with self.assertRaisesRegex(ValueError, "invalid run record"):
            read(FIRST.replace('"duration_s":2400', '"duration_s":-5'))
        with self.assertRaisesRegex(ValueError, "invalid time limit"):
            read(FIRST.replace('"reference_limit_s":2400', '"reference_limit_s":-5'))
        with self.assertRaisesRegex(ValueError, "malformed validation header"):
            read("== validation over invalid")

    def test_keep_exact_seed_numbers_and_escape_notes_in_html(self):
        # A Rust u64 seed must survive browsers whose numbers use 53 bits.
        high = 2**53+1
        text = FIRST.replace('"seed0":1,', f'"seed0":{high},')
        for n in range(1,5):
            text = text.replace(f'"seed":{n},', f'"seed":{high+n-1},')
        batch, = read(text)
        self.assertEqual(batch["experiment"]["seeds"][0]["seed"], str(high))
        note = '</script><p>Text from the pack</p>'
        batch["bands"][0]["source"] = note
        html = report.document([batch])
        self.assertNotIn(note, html)
        embedded = html.split('id="data">',1)[1].split('</script>',1)[0]
        self.assertEqual(json.loads(embedded), [batch])

    def test_no_input_overwrite_and_no_incomplete_run_group(self):
        with tempfile.TemporaryDirectory() as dst:
            source = Path(dst)/"input"
            source.write_text(FIRST, encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "replace an input"):
                report.main([str(source), "--out", str(source)], PARSE)
            self.assertEqual(source.read_text(encoding="utf-8"), FIRST)
        with self.assertRaisesRegex(ValueError, "incomplete validation"):
            read(FIRST.replace("validation over 1", "validation over 2"))
        with self.assertRaisesRegex(ValueError, "expected rb validate"):
            read("empty")
        with self.assertRaisesRegex(ValueError, "no measured scenario"):
            report.document([])


if __name__ == "__main__":
    unittest.main()
