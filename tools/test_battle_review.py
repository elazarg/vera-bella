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

    def test_leader_samples_preserve_missing_positions_and_require_matching_intervals(self):
        row = dict(leader=0, actual_gap_m=90, mark_s=15, believed_gap_m=10, error_m=80)
        first = dict(t=60, people=[None, dict(leader=0, actual_gap_m=20)])
        stop = dict(t=100, people=[None, row])
        run = dict(self.second, people=[dict(id=0), dict(id=1)], leader_every_s=60,
                   leader_samples=[first, stop])
        self.write(2, run)
        self.assertRaises(ValueError, self.packet)
        self.write(1, dict(run, options=dict(run["options"], seed=1)))
        self.assertEqual(self.packet()["runs"][0]["leader_samples"], [first, stop])
        for bad in ([first], [stop], [first, first, stop], [first, dict(stop, people=[None])],
                    [first, dict(stop, people=[None, dict(row, mark_s=101)])],
                    [first, dict(stop, people=[None, dict(row, leader=1)])]):
            self.write(2, dict(run, leader_samples=bad))
            self.assertRaises(ValueError, self.packet)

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
                      msgs=[{"from": 0, "t": 300, "id": 1, "order": None, "to": "All"}], trace=[[301, "recv", 0, 1, 0, "a"]])
        a, b = review["snapshots"](run, replay)
        self.assertEqual(a["people"][0][:5], [10, 10, "well", 1, 0])
        self.assertEqual(b["people"][0][:5], [20, 0, "wounded", 0, 1])
        self.assertEqual([a["people"][0][-1], b["people"][0][-1]], [10, 10])
        self.assertEqual(b["people"][0][8:15], [0, 0, 1, 0, 1, 0, 0])
        # The envelope belongs to its send interval, the receipt to the next.
        self.assertEqual(a["traffic"]["unknown"]["received_clear"], 1)
        self.assertEqual(b["traffic"], {})
        self.assertEqual(a["states"], [[0, 0, "well", "steady", 20, 0]])
        self.assertEqual(b["states"], [[0, 600, "wounded", "steady", 0, 20]])
        self.assertEqual(a["extent"], [[0, 10, 0, 0]])
        self.assertEqual(b["extent"], [[10, 20, 0, 0]])
        # A return to the starting point has zero displacement but a nonzero path.
        replay["frames2"].insert(1, dict(t=150, p=[0, 100, 0, 0, 1 << 22, 0]))
        replay["frames2"].insert(2, dict(t=300, p=[0, -100, 0, 0, 0, 0]))
        a, b = review["snapshots"](run, replay)
        self.assertEqual(a["states"][1:], [[0, 150, "well", "falling_back", 10, 10],
                                           [0, 300, "well", "steady", 20, 20]])
        self.assertEqual(len(b["states"]), 1)
        self.assertEqual(a["extent"], [[0, 10, 0, 0]])
        self.assertEqual(b["extent"], [[0, 20, 0, 0]])
        row = a["people"][0]
        self.assertEqual(row[0], 0)
        self.assertEqual(row[-3:], [20, 10, 20])
        self.assertEqual(len(row), len(review["COLUMNS"]))
        replay["meta"]["seed"] = 1
        self.assertRaises(ValueError, review["snapshots"], run, replay)

    def test_sends_group_by_content_without_counting_the_audience_as_senders(self):
        def message(i, text="", **kwargs):
            return {"from": 0, "t": 1, "id": i, "order": None, "to": "All",
                    "text": "Voice → All: " + text, **kwargs}
        msgs = [message(0, "Report Example"), message(1, "Report Ack", re=0),
                message(2, "Command Example"), message(3, "Code 0"),
                message(4, order=0), message(5, report={"kind": "place"}),
                message(6, "New format")]
        trace = [[2, "recv", i, 2, q, "a"] for i, q in enumerate([0, 0, 1, 2], 1)]
        trace.extend([[2, "recv", 5, 4, 0, "o"], [2, "recv", 6, 0, 1, "a"]])
        samples = [{"t": 5}]
        review["activity"](dict(msgs=msgs, trace=trace), samples)
        counts = samples[0]["traffic"]
        self.assertEqual({k: v["sent"] for k, v in counts.items()},
                         dict(report=2, reply=1, command=1, code=1, order=1, unknown=1))
        self.assertEqual(counts["command"], dict(sent=1, received=1, received_clear=1,
                         clear_receipts=2, partial_receipts=1, garbled_receipts=1))
        self.assertEqual(counts["order"]["received"], 0)
        self.assertEqual(counts["report"]["received"], 1)
        self.assertEqual(counts["report"]["received_clear"], 0)

    def test_order_receipt_uses_person_and_order_for_history_and_message_for_adoption(self):
        msgs = [{"from": 0, "t": 3, "id": mid, "order": 42, "to": "U1"} for mid in (5, 6)]
        trace = [[0, "adopt", 1, -1, 42, ""], [0, "adopt", 2, -1, 41, ""],
                 [4, "recv", 1, 5, 0, "a"], [4, "recv", 2, 5, 1, "a"],
                 [4, "adopt", 2, 5, 42, ""], [6, "recv", 2, 6, 2, "a"],
                 [6, "recv", 3, 6, 0, "o"]]
        a, b = samples = [{"t": 5}, {"t": 10}]
        review["activity"](dict(msgs=msgs, trace=trace), samples)
        self.assertEqual(len(a["orders"]), 2)
        self.assertEqual(len(b["orders"]), 1)
        self.assertEqual([(r["first_prior_s"], r["adopted_from_message_s"])
                          for r in a["orders"] + b["orders"]], [(0, None), (None, 4), (4, None)])
        self.assertEqual(b["orders"][0]["quality"], "garbled")

    def test_envelope_scope_quality_and_order_are_independent(self):
        from collections import Counter
        messages = [{"id": i, "order": 80 if i == 1 else None, "to": to, "t": 0, "from": 3}
                    for i, to in enumerate(["All", "U7", "P2"])]
        trace = [[1, "recv", 2, i, i, "a"] for i in range(3)]
        trace.extend([[1, "recv", 4, 0, 0, "a"], [1, "recv", 4, 1, 0, "o"]])
        events = review["activity"](dict(msgs=messages, trace=trace))
        def tally(who):
            return Counter(label for _, labels in events[who] for label in labels)
        self.assertEqual(tally(2), dict(addressed_receipts=3, personal_receipts=1, unit_receipts=1,
                         broadcast_receipts=1, order_receipts=1, clear_receipts=1, partial_receipts=1,
                         garbled_receipts=1))
        self.assertEqual(tally(3), dict(sent=3, orders_sent=1))
        self.assertEqual(tally(4), dict(addressed_receipts=1, broadcast_receipts=1,
                                       clear_receipts=1, overheard=1))
        relay = dict(messages[2], to="P1", ch="runner:9")
        events = review["activity"](dict(msgs=messages[:2] + [relay], trace=trace))
        self.assertEqual(tally(2)["redirected_receipts"], 1)
        self.assertEqual(tally(2)["personal_receipts"], 0)
        for invalid in [messages[:2], messages + messages[:1], messages[:2] + [dict(messages[2], to="P1")]]:
            self.assertRaises(ValueError, review["activity"], dict(msgs=invalid, trace=trace))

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
