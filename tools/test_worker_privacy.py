"""Offline checks for the boundary between private queue state and published panels."""
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import unittest
from unittest import mock


TOOLS = Path(__file__).resolve().parent


class WorkerPrivacy(unittest.TestCase):
    def test_remote_workers_are_opt_in_and_overridable(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ):
            for key in ("RBQ_REMOTE", "RBQ_REMOTES", "GIT_DIR", "GIT_WORK_TREE"):
                os.environ.pop(key, None)
            repo = Path(tmp)
            subprocess.run(["git", "init", "-q", repo], check=True)
            (repo / "tools").mkdir()
            script = shutil.copyfile(TOOLS / "rbq", repo / "tools/rbq")
            queue = runpy.run_path(str(script))
            self.assertEqual(queue["REMOTES"], [])
            workers = queue["remote_workers"]
            subprocess.run(["git", "-C", repo, "config", "--local", "rbq.remotes",
                            "first.example:2:4096,second.example:1:2048"], check=True)
            self.assertEqual(workers(), [("first.example", 2, 4096), ("second.example", 1, 2048)])
            os.environ["RBQ_REMOTES"] = ""
            self.assertEqual(workers(), [])
            os.environ["RBQ_REMOTES"] = "other.example:3:1024"
            self.assertEqual(workers(), [("other.example", 3, 1024)])
            os.environ["RBQ_REMOTE"] = "none"
            self.assertEqual(workers(), [])

    def test_collect_hides_aliases_and_checkout_path(self):
        collect = runpy.run_path(str(TOOLS / "panel"))["collect"]
        hosts = ["first.example", None, "second.example", "first.example"]

        def record(i):
            return dict(state="done", remote=hosts[i], wall=1.0, finished=1.0, cpu_s=1.0), ""

        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "report.json"
            pending = Path(tmp) / "report.json.pending"
            opts = {"with": [str(TOOLS / "panel")], "out": str(out), "head": "rev",
                    "runs": 1, "seed0": 1, "limit": None}
            jobs = [dict(job=i, scenario="example", pack="test", runs=1, note="") for i in range(len(hosts))]
            pending.write_text(json.dumps(dict(opts=opts, jobs=jobs, skipped=[], t0=0)))
            with mock.patch.dict(collect.__globals__, job_record=record, subprocess=mock.Mock()), redirect_stdout(io.StringIO()):
                self.assertEqual(collect(str(pending)), 0)
            text = out.read_text()
            self.assertNotIn(".example", text)
            self.assertNotIn(str(TOOLS.parent), text)
            report = json.loads(text)
            self.assertEqual(report["with"], ["tools/panel"])
            self.assertEqual([s["remote"] for s in report["scenarios"]],
                             ["worker-1", None, "worker-2", "worker-1"])
            self.assertEqual(report["cpu_s"], 4.0)


if __name__ == "__main__":
    unittest.main()
