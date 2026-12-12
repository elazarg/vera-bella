import gzip
import json
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOLS = Path(__file__).resolve().parent


class ViewerStageTest(unittest.TestCase):
    def test_payload_formats_and_local_integrity(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            (root / "tools").mkdir()
            tool = root / "tools" / "viewer-stage"
            shutil.copyfile(TOOLS / "viewer-stage", tool)
            render = root / "render"
            source = render / "gallery"
            (source / "nested").mkdir(parents=True)
            (render / "index.html").write_text("viewer fixture", encoding="utf-8")
            rng = random.Random(0)
            originals = {
                "nested/plain.json": b"plain" * 5,
                "empty.json": b"",
                "compress.json": b"repeat" * 800,
                "gzip-parts.json": rng.randbytes(2500) + b"repeat" * 800,
                "raw-parts.json": rng.randbytes(2700),
            }
            for name, content in originals.items():
                (source / name).write_bytes(content)
            (source / "index.json").write_text(json.dumps({"entries": [
                {"file": name, "bytes": len(data), "parts": ["stale"], "transfer_bytes": 1}
                for name, data in originals.items()
            ]}), encoding="utf-8")

            def stage(out, *options):
                subprocess.run([sys.executable, str(tool), "--out", str(out),
                                "--max-mb", "0.0009765625", *options], check=True, capture_output=True)
                return json.loads((out / "gallery/index.json").read_text())

            out = root / "staged"
            manifest = stage(out)
            self.assertEqual(stage(root / "again"), manifest)
            entries = {entry["file"]: entry for entry in manifest["entries"]}
            self.assertNotIn("parts", entries["nested/plain.json"])
            self.assertNotIn("parts", entries["empty.json"])
            self.assertEqual(entries["compress.json"]["parts"], ["compress.json.gz"])
            self.assertEqual(entries["gzip-parts.json"]["parts"], [
                f"gzip-parts.json.gz.part{k}" for k in (1, 2, 3)
            ])
            self.assertEqual(entries["raw-parts.json"]["parts"], [
                f"raw-parts.p{k}.json" for k in (1, 2, 3)
            ])
            for name, entry in entries.items():
                parts = entry.get("parts", [name])
                raw = [(out / "gallery" / path).read_bytes() for path in parts]
                self.assertTrue(all(len(part) <= 1024 for part in raw))
                self.assertEqual(raw, [(root / "again" / "gallery" / path).read_bytes() for path in parts])
                data = b"".join(raw)
                if "transfer_bytes" in entry:
                    self.assertEqual(entry["transfer_bytes"], len(data))
                    self.assertLess(len(data), len(originals[name]))
                    data = gzip.decompress(data)
                self.assertEqual(data, originals[name])
            self.assertNotIn("transfer_bytes", entries["raw-parts.json"])
            self.assertNotIn("transfer_bytes", entries["nested/plain.json"])
            payloads = (out / "gallery").rglob("*")
            self.assertEqual({p.relative_to(out).as_posix() for p in payloads if p.is_file()},
                             {"gallery/index.json"} | {"gallery/" + part for name, entry in entries.items()
                                                       for part in entry.get("parts", [name])})
            served = json.loads((out / "served.json").read_text())
            self.assertEqual(served[-2:], ["index.html", "gallery/index.json"])
            subprocess.run([sys.executable, str(TOOLS / "replay-audit"), str(out / "gallery/index.json"),
                            "--source-dir", str(source)], check=True, capture_output=True)
            stage(out, "--gzip-level", "1")
            subprocess.run([sys.executable, str(TOOLS / "replay-audit"), str(out / "gallery/index.json"),
                            "--source-dir", str(source)], check=True, capture_output=True)


if __name__ == "__main__":
    unittest.main()
