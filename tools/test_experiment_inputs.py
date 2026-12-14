"""Deterministic experiment inputs. No worker or queue daemon required."""
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parent
QUEUE = runpy.run_path(str(TOOLS / "rbq"))


class ExperimentInputs(unittest.TestCase):
    def test_cache_separates_overrides_and_wip(self):
        job = dict(kind="rb", args=["validate", "--runs", "4"])
        keys = {QUEUE["cache_path"](dict(job, env=env), "binary") for env in [
            {}, {"RB_WIP": "1"}, {"RB_DOCTRINE_ON": "A"}, {"RB_DOCTRINE_OFF": "A"},
            {"RB_DOCTRINE_ON": "A", "RB_DOCTRINE_OFF": "B"}]}
        self.assertEqual(len(keys), 5)
        self.assertNotIn(None, keys)

    def test_queue_cache_bypass_reaches_comparison_commands(self):
        args = QUEUE["run_args"]
        with patch.dict(os.environ, RB_DOCTRINE_ON="", RB_DOCTRINE_OFF=""):
            for cmd in ("xab", "fingerprint", "validate-quick", "memo"):
                request = [cmd, "--", "run"] if cmd == "memo" else [cmd, "--runs", "4"]
                self.assertEqual(args({}, request), request)
                self.assertEqual(args({"no_cache": True}, request), [cmd, "--no-cache", *request[1:]])
        with patch.dict(os.environ, RB_DOCTRINE_OFF="A"):
            self.assertEqual(args({}, ["fingerprint"]), ["fingerprint", "--no-cache"])
            self.assertEqual(args({}, ["run"]), ["run"])

    def test_transitive_pack_snapshot(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            for name in ("example", "base", "other", "third", "unused"):
                directory = root / name
                directory.mkdir()
                (directory / "pack.toml").write_text(f'id = "{name}"\ntitle = "{name}"\n')
            (root / "example/parent.toml").write_text('  base = "base"\n')
            (root / "example/units.toml").write_text('[[unit]]\nlike = "other:a"\n')
            (root / "base/nested.toml").write_text('[item]\na = {cartridge = "third:b"}\n')
            (root / "other/more.toml").write_text('[item]\nlike = "third:b"\n')
            (root / "third/edit.toml").write_text('version = "edited"\n')
            (root / "example/scenarios").mkdir()
            (root / "example/scenarios/s.toml").write_text('[x]\nlike = "unused:b"\n')
            data = QUEUE["pack_tar"](str(root / "example"))
            with tarfile.open(fileobj=io.BytesIO(data)) as tar:
                self.assertCountEqual([m.name for m in tar if m.isdir() and "/" not in m.name],
                                      ["example", "base", "other", "third"])
                self.assertEqual(tar.extractfile("third/edit.toml").read(), b'version = "edited"\n')

    def test_real_pack_siblings(self):
        for name, sibling in [("1917-palestine", "napoleonic"), ("1944-british", "1916")]:
            data = QUEUE["pack_tar"](str(TOOLS.parent / "data/eras" / name))
            with tarfile.open(fileobj=io.BytesIO(data)) as tar:
                self.assertIn(sibling + "/pack.toml", tar.getnames())

    def test_heldout_export_survives_until_collection(self):
        collect = runpy.run_path(str(TOOLS / "panel"))["collect"]
        panel = collect.__globals__
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, HOME=tmp):
            root = Path(panel["new_submission"]())
            pending = root / "heldout.json.pending"
            pack = root / "data/eras/example/pack.toml"
            pack.parent.mkdir(parents=True)
            pack.write_text('id = "example"')
            out = Path(tmp) / "result.json"
            opts = dict(rev="abc", runs=1, seed0=1, limit=None, out=str(out))
            opts["with"] = None
            job = dict(job=1, pack="example", scenario="demo", runs=1, note="")
            pending.write_text(json.dumps(dict(opts=opts, t0=0, jobs=[job], skipped=[],
                                               heldout={"packs": ["example"]})))
            rec = {"state": "running"}
            with patch.dict(panel, job_record=lambda jid: (rec, ""), show=lambda _: None,
                            heldout_score=lambda _: None), patch("subprocess.run"), patch("builtins.print"):
                with self.assertRaises(SystemExit):
                    collect(str(pending))
                self.assertTrue(pack.exists() and pending.exists())
                self.assertFalse(out.exists())
                rec["state"] = "done"
                self.assertEqual(collect(str(pending)), 0)
                self.assertTrue(out.exists())
                self.assertFalse(root.exists())

    def test_seed_evidence_and_legacy_reports(self):
        parse = runpy.run_path(str(TOOLS / "panel"))["parse_validate"]
        header = ("== validation over 1 scenarios × 2 runs\n"
                  "  demo  attacker success 0%  attacker incap 0  defender incap 0  ratio 0  hits<183m 0 (0 hits)  rounds/hit 0\n")
        band = "  arrival 0.00   band 0.00–1.00 ok  [case]\n#stat 0 1 0 mean 0,1 - | arrival\n"
        self.assertNotIn("experiment", parse(header + band)["scenarios"]["demo"])
        experiment = dict(version=1, options=dict(scenario="demo", runs=2, seed0=7),
                          seeds=[dict(seed=7), dict(seed=8)])
        rows = [dict(scenario="demo", seed=7, value=None, status="event_absent"),
                dict(scenario="demo", seed=8, value=0, status="observed")]
        evidence = dict(version=1, label="arrival", seeds=rows)
        prefix = header + "#experiment-json " + json.dumps(experiment) + "\n" + band + "#evidence-json "
        block = parse(prefix + json.dumps(evidence))["scenarios"]["demo"]
        self.assertEqual(block["experiment"], experiment)
        self.assertEqual(block["bands"][0]["evidence"], evidence)
        rows.reverse()
        with self.assertRaises(SystemExit), patch("builtins.print"):
            parse(prefix + json.dumps(evidence))

    def test_overlapping_heldout_submissions(self):
        export = runpy.run_path(str(TOOLS / "panel"))["export_packs"]
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, HOME=tmp):
            root = Path(tmp) / "repo"
            root.mkdir()
            git = ["git", "-C", str(root)]
            subprocess.run([*git, "init", "-q"], check=True)
            rel = "data/eras/example/pack.toml"
            file = root / rel
            file.parent.mkdir(parents=True)
            file.write_text('title = "original"\n')
            subprocess.run([*git, "add", rel], check=True)
            rev = subprocess.check_output([*git, "write-tree"], text=True).strip()
            export.__globals__["REPO"] = str(root)
            options = {"with": [rel], "head": rev}
            file.write_text('title = "first"\n')
            a = Path(export(options))
            file.write_text('title = "second"\n')
            b = Path(export(options))
            self.assertNotEqual(a, b)
            self.assertEqual((a / "example/pack.toml").read_text(), 'title = "first"\n')
            self.assertEqual((b / "example/pack.toml").read_text(), 'title = "second"\n')


if __name__ == "__main__":
    unittest.main()
