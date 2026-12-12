import contextlib
import io
from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest


class BandFilesTest(unittest.TestCase):
    def test_revision_inventory_filters_files_and_preserves_order(self):
        panel = runpy.run_path(str(Path(__file__).with_name("panel")))
        band_files = panel["band_files"]
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            git = ["git", "-C", str(root)]
            subprocess.run([*git, "init", "-q"], check=True)
            band_files.__globals__["REPO"] = str(root)

            files = {
                ".gitattributes": b"data/eras/base/validation.toml export-ignore\n",
                "data/eras/base/validation.toml": b'[[band]]\r\nlabel = "one"\r\nlo = 0.0\r\n',
                "data/eras/base/pack.toml": b'id = "base"\n',
                "data/eras/base/scenarios/ignore.toml": b"nested = true\n",
                "data/eras/base/readme.txt": b"plain text\n",
                "data/eras/base-child/validation.toml": b'[[band]]\nlabel = "two"\nlo = 1.0\n',
                "data/eras/base-child/bad.toml": b"invalid = [\n",
                "data/eras/unowned.toml": b"lo = 0.0\n",
            }
            for name, data in files.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
            subprocess.run([*git, "add", "."], check=True)
            revision = subprocess.check_output([*git, "write-tree"], text=True).strip()
            (root / "data/eras/base/pack.toml").write_text('id = "working-copy"\n', encoding="utf-8")
            with contextlib.redirect_stderr(io.StringIO()) as stderr:
                parsed = band_files(revision)
            self.assertEqual(parsed, [
                ("data/eras/base/pack.toml", {"id": "base"}),
                ("data/eras/base/validation.toml", {"band": [{"label": "one", "lo": 0.0}]}),
                ("data/eras/base-child/validation.toml", {"band": [{"label": "two", "lo": 1.0}]}),
            ])
            self.assertIn(f"{revision[:12]}:data/eras/base-child/bad.toml does not parse", stderr.getvalue())
            (root / "data/eras/base-child/bad.toml").unlink()
            self.assertEqual(dict(band_files())["data/eras/base/pack.toml"], {"id": "working-copy"})
            with contextlib.redirect_stderr(io.StringIO()) as stderr, self.assertRaises(SystemExit) as exit:
                band_files("missing-reference")
            self.assertEqual(exit.exception.code, 2)
            self.assertIn("no commit missing-reference with data/eras", stderr.getvalue())


if __name__ == "__main__":
    unittest.main()
