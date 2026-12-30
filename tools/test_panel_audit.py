"""Offline checks. Run python3 -B tools/test_panel_audit.py."""
from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import panel_audit as audit

panel = runpy.run_path(str(audit.ROOT / "tools/panel"))
REG = audit.tomllib.loads(audit.REGISTRY.read_text())["family"]


class AuditTests(unittest.TestCase):
    def test_all_labeled_scenario_checks_are_registered(self):
        with redirect_stdout(io.StringIO()):
            audit.main(["audit", "--rev", "HEAD", "--strict-families"], panel["bands_of"], panel["OUTCOME_METRICS"])

    def test_readiness_uses_measured_revision_and_registry_is_reproducible(self):
        saved = audit.ROOT / "docs/panel/heldout-71847c4.json"
        def run(*args):
            with redirect_stdout(io.StringIO()):
                audit.main(["audit", str(saved), *args], panel["bands_of"], panel["OUTCOME_METRICS"])
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "audit.json"
            with self.assertRaisesRegex(ValueError, "incomplete family"):
                run("--registry-rev", "b1f8c9f", "--strict-families")
            run("--registry-rev", "b1f8c9f", "--out", str(out))
            old = json.loads(out.read_text())
            self.assertEqual(old["summary"]["groups"]["unregistered"]["checks"], 24)
            self.assertEqual(old["registry_rev"], audit.revision("b1f8c9f"))
            updated = Path(d) / "new.json"
            run("--strict-families", "--out", str(updated))
            new = json.loads(updated.read_text())
            self.assertEqual(old["panel_sha256"], new["panel_sha256"])
            self.assertNotEqual(old["registry_sha256"], new["registry_sha256"])
            self.assertEqual(new["summary"]["groups"]["held_out"]["statuses"],
                             {"met": 36, "miss": 77, "undefined": 13})
            parts = new["summary"]["readiness"]
            self.assertEqual({k: (v["cases"], v["checks"]) for k, v in parts.items()},
                             {"ready history": (7, 9), "ready drill": (6, 11),
                              "wip history": (15, 103), "wip drill": (2, 3)})
            self.assertEqual(parts["ready history"]["family_fit"], 9)
            self.assertEqual(parts["wip history"]["outcome_statuses"], {"met": 3, "miss": 8})
            self.assertEqual(parts["ready history"]["outcome_statuses"], {"met": 1})
            self.assertEqual(sum(g["outcomes"] for g in parts.values()), 12)
            self.assertEqual(new["summary"]["held_out_without_outcomes"]["statuses"],
                             {"met": 32, "miss": 69, "undefined": 13})
            results = [r for r in new["checks"] if r["outcome"] and r["role"] == "held_out"]
            self.assertEqual(len({r["case"] for r in results}), 11)
            self.assertEqual(sum(r["simulation_sample"]["count"] == 0 for r in results), 8)
            self.assertTrue(all(r["simulation_sample"]["exact_95"][0] < .5 <
                                r["simulation_sample"]["exact_95"][1] for r in results))

    def test_seed_intervals_and_uncertain_denominators(self):
        self.assertAlmostEqual(audit.exact_interval(0, 4)[1], 0.6023646356)
        self.assertAlmostEqual(audit.exact_interval(4, 4)[0], 0.3976353644)
        self.assertAlmostEqual(audit.exact_interval(2, 10)[0], 0.0252107263)
        self.assertAlmostEqual(audit.exact_interval(2, 10)[1], 0.5560954623)
        self.assertIsNone(audit.outcome_sample(dict(precision="rounded", value=0.0, runs=4)))
        self.assertIsNone(audit.outcome_sample(dict(precision="full", value=0.333, runs=4)))
        self.assertIsNone(audit.outcome_sample(dict(precision="full", value=None, runs=4)))
        with self.assertRaises(ValueError):
            audit.exact_interval(5, 4)

    def test_contributions_apply_floors_only_after_pooling(self):
        for fin, first, second, total in (("ratio", None, 0.25, 0.75),
                                           ("ratio-max1", 2, 0.25, 0.75),
                                           ("one-minus-ratio", None, 0.75, 0.25),
                                           ("means-ratio", 20, 0.25, 0.75)):
            with self.subTest(fin=fin):
                sums = [3, 4, 2] if fin == "means-ratio" else [3, 4]
                saved = dict(label="losses", fin=fin, stat_sums=sums, value=total)
                rows = [dict(seed=7, numerator=2, denominator=0, runs=1, value=first),
                        dict(seed=8, numerator=1, denominator=4, runs=1, value=second)]
                audit.check_contributions(saved, rows)
                # Even a proportional change preserving the answer must fail.
                with self.assertRaisesRegex(ValueError, "pooled result"):
                    audit.check_contributions(dict(saved, stat_sums=[6, 8] + sums[2:]), rows)
                with self.assertRaisesRegex(ValueError, "seed 8"):
                    audit.check_contributions(saved, [rows[0], dict(rows[1], value=5)])

    def test_quantile_evidence_preserves_missing_measurements(self):
        saved = dict(label="range", fin="quantile", observations=3, value=125)
        rows = [dict(seed=1, observations=3, value=125), dict(seed=2, observations=0, value=None)]
        audit.check_contributions(saved, rows)
        with self.assertRaisesRegex(ValueError, "quantile counts"):
            audit.check_contributions(dict(saved, observations=4), rows)
        with self.assertRaisesRegex(ValueError, "quantile counts"):
            audit.check_contributions(saved, [rows[0], dict(rows[1], value=0)])

    def test_seed_contributions_reproduce_the_band(self):
        b = dict(metric="event_time", label="arrival", scenario="demo", lo=0, hi=10)
        rows = [dict(scenario="demo", seed=7, status="event_absent", numerator=0, denominator=0),
                dict(scenario="demo", seed=8, status="observed", numerator=3, denominator=1)]
        saved = dict(b, fin="mean", mean_n=1, ok=True, value=3,
                     evidence=dict(b, version=1, seeds=rows))
        info = audit.measure(b, saved, 2)
        self.assertEqual(info["seed_statuses"], {"observed": 1, "event_absent": 1})
        self.assertEqual(info["contributing_runs"], 1)
        rows[1]["numerator"] = 4
        with self.assertRaisesRegex(ValueError, "pooled result"):
            audit.measure(b, saved, 2)
        rows[1]["seed"] = 7
        with self.assertRaisesRegex(ValueError, "mismatched seed"):
            audit.measure(b, saved, 2)

    def test_scope_counts_complete_families_across_packs(self):
        def row(pack, family, status="met", role="held_out", selection="unknown"):
            return dict(case=f"{pack}/x", family=family, role=role, status=status,
                        selection=selection, family_fit=False)
        rows = [row("a", "x"), row("b", "x", role="fitted"),
                row("a", "y"), row("b", "y", "undefined"), row("a", "z", "miss"),
                row("a", "z", "met"), row("a", "u", selection="unregistered"),
                row("a", "d", selection="drill")]
        counts = audit.family_coverage(rows)
        self.assertEqual(counts["overall"]["families"], ["x", "y", "z"])
        self.assertEqual(counts["overall"]["checks"], 5)
        self.assertEqual(counts["packs"]["a"]["with_fit"], ["x"])
        self.assertEqual(counts["packs"]["a"]["without_recorded_fit"], ["y", "z"])
        self.assertEqual(counts["packs"]["a"]["fully_measured_without_recorded_fit"], ["z"])
        self.assertEqual(counts["packs"]["b"]["fully_measured_without_recorded_fit"], [])

    def test_1973_retrospective_aliases(self):
        families = audit.members(REG)
        self.assertEqual(families["1973/hamutal-talisman"], families["1973/wadi-mabouk"])
        self.assertNotEqual(families["1973/nafakh"], families["1973/hamutal-talisman"])

    def test_proposed_cases_are_already_disclosed(self):
        claims = audit.tomllib.loads((audit.REGISTRY.parent / "claims-next.toml").read_text())
        proposed = {r["pack"] + "/" + r["scenario"] for r in claims["band"]}
        self.assertFalse(proposed - audit.members(REG).keys())

    def test_baseline_and_saved_proof(self):
        bands, tags = audit.inventory("a8d72df", panel["bands_of"])
        rows = audit.audit(bands, tags, REG, {})
        held = [r for r in rows if r["role"] == "held_out"]
        self.assertEqual(audit.summarize(held)["families"], 21)
        self.assertEqual([len(held), sum(r["same_case_fit"] for r in held),
                          sum(r["family_fit"] for r in held)], [87, 17, 36])
        self.assertEqual(audit.Counter(r["group"] for r in held),
                         {"drill": 8, "history with fit": 34, "history without recorded fit": 45})
        path = audit.ROOT / "docs/panel/heldout-693c8c5-proof.json"
        data, rev, _ = audit.panel_data(path)
        with self.assertRaises(ValueError):
            audit.panel_data(path, "a8d72df")
        bands, fits = audit.inventory(rev, panel["bands_of"])
        rows = audit.audit(bands, fits, REG, data)
        held = [r for r in rows if r["role"] == "held_out"]
        stats = audit.summarize(held)
        self.assertEqual(stats["statuses"], {"met": 7, "miss": 15, "undefined": 2, "unrun": 60})
        self.assertAlmostEqual(stats["family_mean"], (1/2 + 2/4 + 2/11 + 2/7) / 4)
        data["scenarios"][-1]["exit"] = 1
        rows = audit.audit(bands, fits, REG, data)
        self.assertNotIn("valley", audit.summarize([r for r in rows if r["role"] == "held_out"])["complete"])

    def test_stats_exact_bounds_and_missing_time(self):
        for value, n in (("NaN", 0), ("0.0051", 2)):
            output = (f"  duration   {value}   band   0.01–0.01   MISS  held-out  [source]\n"
                      f"#stat 0.0052 0.0052 {value} mean 0.0102,{n} - | duration\n")
            saved = panel["parse_validate"](output)["pack_wide"][0]
            info = audit.measure(dict(saved, metric="event_time"), saved, 4)
            self.assertEqual(info["contributing_runs"], n)
            if n:
                self.assertAlmostEqual(info["signed_miss"], -0.0001)
            else:
                self.assertEqual(info["status"], "undefined")
                self.assertNotIn("signed_miss", info)
            with self.assertRaises(ValueError):
                audit.measure(dict(saved, metric="event_time", lo=0), saved, 4)

    def test_unregistered_and_duplicate(self):
        b = dict(scenario="unlisted", metric="event_share", label="x", lo=0, hi=1, grade="A")
        rows = audit.audit([("pack", b)], [], REG, {})
        self.assertEqual(rows[0]["group"], "unregistered")
        with self.assertRaises(ValueError):
            audit.audit([("pack", b)] * 2, [], REG, {})
        with self.assertRaises(ValueError):
            audit.scenario_index({"scenarios": [dict(pack="a", scenario="b")] * 2})

    def test_refuse_rescored_and_truncated_runs(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "data.json"
            for extra in [dict(rescored="yes"), dict(limit=10), {"with": ["file"]}]:
                path.write_text(json.dumps(dict(rev="a8d72df", **extra)))
                with self.assertRaises(ValueError):
                    audit.panel_data(path)


PROTOCOL = """
population = "synthetic service desk"
frame = "all shifts listed in the roster"
endpoint = "handover logged"
window = "by the end of the shift"
exclusions = "none"
blind_review = "fixture only"
selection = "consecutive"
metric = "event_share"
baseline = 0.5
seed0 = 1
runs = 4
[[case]]
family = "one"
case = "example/first"
record = "roster 1"
local_fits = 0
"""
INSTRUMENT = """
[[band]]
scenario = "first"
metric = "event_share"
label = "handover"
source = "prospective"
grade = "T"
lo = 0
hi = 1
"""


class StudyTests(unittest.TestCase):
    def setUp(self):
        self.plan = audit.tomllib.loads(PROTOCOL)
        self.band = audit.tomllib.loads(INSTRUMENT)["band"][0]
        saved = dict(self.band, value=0.75, fin="mean", mean_n=4, ok=True)
        self.scenario = dict(pack="example", scenario="first", runs=4, state="done", exit=0,
                             summary={}, bands=[saved])
        self.data = dict(seed0=1, scenarios=[self.scenario])

    def test_score_and_selection(self):
        forecasts = {k: dict(probability=p) for k, p in zip("abc", [0.75, 0.25, 0.5])}
        frozen = dict(protocol=self.plan, forecasts=forecasts)
        labels = {k: dict(observed=y, source="fixture") for k, y in zip("abc", [True, False, "unknown"])}
        result = audit.score(frozen, labels)
        self.assertEqual(result["frame_fraction_bounds"], [1/3, 2/3])
        self.assertEqual(result["brier_observed"], 0.0625)
        self.assertEqual(result["baseline_brier_observed"], 0.25)
        self.plan["selection"] = "purposeful"
        self.assertNotIn("frame_fraction_bounds", audit.score(frozen, labels))
        labels.pop("c")
        with self.assertRaises(ValueError):
            audit.score(frozen, labels)

    def test_contamination_and_partial_seeds(self):
        def freeze(tags=()):
            return audit.freeze(self.plan, self.data, REG, [("example", self.band)], tags)
        self.assertEqual(freeze()["one"]["probability"], 0.75)
        with self.assertRaises(ValueError):
            freeze([["first"]])
        self.scenario["runs"] = 2
        with self.assertRaises(ValueError):
            freeze()
        self.scenario["runs"] = 4
        self.band["lo"] = 0.5
        with self.assertRaises(ValueError):
            freeze()
        self.band["lo"] = 0
        self.plan["case"][0]["family"] = "valley"
        with self.assertRaises(ValueError):
            freeze()

    def test_first_prediction_survives_later_edits(self):
        # Standalone fixture with no connection to the project index or queue.
        with tempfile.TemporaryDirectory() as d, patch.object(audit, "ROOT", Path(d)):
            root = Path(d)
            def git(*args):
                return subprocess.check_output(["git", "-C", d, "-c", "user.name=Fixture",
                                                "-c", "user.email=fixture@example.invalid", *args])
            def invoke(*args):
                output = io.StringIO()
                with redirect_stdout(output):
                    audit.main(["study", *args], panel["bands_of"])
                return output.getvalue()
            git("init", "-q")
            pack = root / "data/eras/example"
            pack.mkdir(parents=True)
            (pack / "validation.toml").write_text(INSTRUMENT)
            (root / "plan.toml").write_text(PROTOCOL)
            git("add", "data", "plan.toml")
            git("commit", "-qm", "protocol")
            data = root / "panel.json"
            data.write_text(json.dumps(dict(self.data, rev=audit.revision("HEAD"))))
            out = root / audit.PREDICTIONS / "test.json"
            invoke("freeze", "plan.toml", str(data), "--out", str(out))
            git("add", audit.PREDICTIONS)
            git("commit", "-qm", "first")
            with self.assertRaises(ValueError):
                invoke("freeze", "plan.toml", str(data), "--out", str(out.with_name("again.json")))
            out.write_text("{}")
            git("commit", "-qm", "later", str(out))
            labels = root / "observations.toml"
            labels.write_text('[outcome.one]\nobserved=true\nsource="fixture"\n')
            result = json.loads(invoke("score", str(out.relative_to(root)), str(labels)))
            self.assertEqual(result["brier_observed"], 0.0625)


if __name__ == "__main__":
    unittest.main()
