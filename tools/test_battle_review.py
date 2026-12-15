"""The review tools verify provenance and expose observations. Agents supply opinions."""
import contextlib
import gzip
import io
import json
from pathlib import Path
import runpy
import tempfile
import unittest

import panel_audit as audit

review = runpy.run_path(str(Path(__file__).with_name("battle-review")))
panel = review["PANEL"]


class Measurements(unittest.TestCase):
    def test_hint_has_no_verdict_even_at_extremes(self):
        for value, n in (("0", 1), ("10", 1), ("NaN", 0)):
            text = (f"  arrival  {value}   band  0.00–1.00  hint  held-out  [source]\n"
                    f"#stat 0 1 {value} mean 0,{n} - | arrival\n")
            b = panel["parse_validate"](text)["pack_wide"][0]
            self.assertNotIn("ok", b)
            row = audit.measure(dict(b, metric="event_time"), b, 1)
            self.assertEqual(row["status"], "observed" if n else "undefined")
            self.assertNotIn("signed_miss", row)
            row.update(family="demo", case="x/demo", grade="T", run_share=False)
            self.assertIsNone(audit.summarize([row])["family_mean"])

    def test_ungraded_panels_compare_windows_when_values_match(self):
        with tempfile.TemporaryDirectory() as tmp:
            paths = []
            for limit in [1, 1800]:
                path = Path(tmp) / f"{limit}.json"
                paths.append(str(path))
                exp = dict(options=dict(time_limit_s=limit), reference_limit_s=1800,
                           seeds=[dict(seed=1, duration_s=limit, end_rule="time_limit",
                                       observation="short_deadline" if limit == 1 else "deadline")])
                row = dict(pack="p", scenario="demo", runs=1, experiment=exp,
                           bands=[dict(label="sample", value=1, lo=0, hi=1)])
                path.write_text(json.dumps(dict(runs=1, seed0=1, scenarios=[row])))
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                panel["cmd_diff"](paths)
                panel["cmd_report"](paths)
            self.assertIn("short_deadline", output.getvalue().splitlines()[1])
            self.assertNotIn("MISS", output.getvalue())


class Packets(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name)
        self.rev = "0123456789ab" + "0" * 28
        self.info = dict(case="p/demo", reference_limit_s=100)
        for seed in [1, 2]:
            run = dict(schema=1, pack="p", hash="hash", build=self.rev[:12],
                       options=dict(scenario="demo", seed=seed, time_limit_s=100),
                       stop=dict(limit_s=100, met_s=100, end_s=100, deadline_rule=True),
                       end="TimeLimit", end_s=100, people=[dict(id=0)])
            self.write(seed, run)
        self.second = run

    def write(self, seed, run):
        (self.path / f"demo.{seed}.json").write_text(json.dumps(run))

    def packet(self, seeds=(1, 2)):
        return review["packet"](self.info, self.rev, list(seeds), self.path)

    def test_wrong_case_seed_build_pack_options_or_window(self):
        for seeds in ([1], [1, 1]):
            self.assertRaises(ValueError, self.packet, seeds)
        for patch in (dict(build="other"), dict(hash="other"), dict(pack="other"),
                      dict(end_s=1), dict(options=dict(self.second["options"], seed=1)),
                      dict(options=dict(self.second["options"], variants=["custom"])),
                      dict(options=dict(self.second["options"], scenario="other")),
                      dict(options=dict(self.second["options"], time_limit_s=1))):
            self.write(2, dict(self.second, **patch))
            self.assertRaises(ValueError, self.packet)

    def test_matching_replay_preserves_time_and_interpolates_keyed_positions(self):
        run = self.second
        run.update(end_s=600, stop=dict(end_s=600))
        replay = dict(meta=dict(build=run["build"], pack="p", pack_hash="hash",
                                options=run["options"], scenario="demo", seed=2,
                                track_err_m=.3, objective=[30, 0]),
                      stop=run["stop"], outcome=run["end"], persons=[{}],
                      frames2=[dict(t=0, p=[0, 100, 0, 0, 0, 0]),
                               dict(t=600, p=[0, 200, 0, 0, 4, 0])],
                      msgs=[{"from": 0, "t": 300}], trace=[[301, "recv", 0, 1, 0, "a"]])
        a, b = review["snapshots"](run, replay)
        self.assertEqual(a["people"][0][:5], [10, 10, "well", 1, 0])
        self.assertEqual(b["people"][0][:5], [20, 0, "wounded", 0, 1])
        replay["meta"]["seed"] = 1
        self.assertRaises(ValueError, review["snapshots"], run, replay)

    def test_reviews_bind_separate_opinions_to_evidence(self):
        raw = json.dumps(self.packet()).encode()
        file = self.path / "p/demo.json.gz"
        file.parent.mkdir()
        file.write_bytes(gzip.compress(raw))
        opinions = [dict(reviewer=a, judgment=j, reason="seeds 1 and 2", limits="short")
                    for a, j in [("A", "concerns"), ("B", "positive")]]
        entry = dict(case="p/demo", sha256=audit.digest(raw), reviews=opinions)
        def load():
            (self.path / "reviews.json").write_text(json.dumps(dict(revision=self.rev, cases=[entry])))
            return review["read_reviews"](self.path, self.rev, {"p/demo": self.info})
        self.assertEqual(load()["p/demo"], {"A": "concerns", "B": "positive"})
        opinions.append(opinions[0])
        self.assertRaises(ValueError, load)
        opinions.pop()
        file.write_bytes(gzip.compress(raw + b" "))
        self.assertRaises(ValueError, load)
