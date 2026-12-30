"""The reading copy is source-bound and does not expose other opinions."""
import base64
from copy import deepcopy
import gzip
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest.mock import patch

import panel_audit as audit
import review_reader as reader

REV = "ad" * 20
NAME = "p/trial"
NOTES = b"""# Notes from this revision
title = "A </script> in the scenario notes"
"""
BIG = 2**64 - 1


def packet():
    people = [dict(id=i, root=i, unit="Unit " + str(i), entered=0, m10=None, m50=None,
                   spoke=None, received=None, nerve=None, wounded=0 if not i else None)
              for i in range(2)]
    run = dict(end_s=10, people=people, samples=[dict(t=10, people=[["well", 1], None])])
    return dict(case=NAME, revision=REV, seeds=[0, BIG], runs=[run, deepcopy(run)], prompt="Who moved?",
                reference_limit_s=10, notes="data/eras/p/scenarios/trial.toml", family="small",
                family_fit=False, hints=[], readiness="ready", sample_columns=["status", "sent"])


def extract(html):
    return json.loads(re.search(r"^const archive=(.*);$", html, re.M)[1])


class ReadingCopy(unittest.TestCase):
    def setUp(self):
        self.packet = packet()
        self.raw = json.dumps(self.packet, separators=(",", ":")).encode()
        self.packed = gzip.compress(self.raw, mtime=0)
        self.sha = audit.digest(self.raw)

    def test_one_original_packet_64_bit_seeds_and_inert_text(self):
        with patch.object(audit, "git", return_value=NOTES) as git:
            html = reader.brief(self.packet, self.packed, self.sha)
            git.assert_called_once_with("show", REV + ":" + self.packet["notes"])
        self.assertNotIn("A </script> in the scenario", html)
        model = extract(html)
        self.assertTrue(model["brief"])
        self.assertNotIn("counts", model)
        record, = model["cases"][0]["records"]
        self.assertNotIn("reviews", record)
        self.assertNotIn("register", record)
        self.assertEqual(record["seeds"], ["0", str(BIG)])
        self.assertEqual(base64.b64decode(record["gzip"]), self.packed)
        self.assertEqual(record["source"]["text"], NOTES.decode())
        self.assertEqual(record["source"]["sha256"], audit.digest(NOTES))

    def test_late_changes_to_register_cannot_substitute_another_packet(self):
        directory = Path("notes")
        opinion = dict(reviewer="One", judgment="insufficient",
                       reason="Unclear </script>", limits="Two examples")
        entry = dict(sha256=self.sha, reviews=[opinion])
        ref = dict(sha256=self.sha, revision=REV, register="round1/reviews.json")
        report = dict(revision=REV, cases=[dict(case=NAME, listed=True, records=[ref])])
        archive = reader.Register()
        with patch.object(audit, "git", return_value=NOTES) as git:
            archive.collect(directory / "round1", self.packet, self.packed, entry)
            html = archive.html(directory, {NAME: self.packet}, report)
            self.assertEqual(git.call_count, 1)
        self.assertNotIn(opinion["reason"], html)
        record, = extract(html)["cases"][0]["records"]
        self.assertEqual(record["reviews"], [opinion])
        self.assertEqual(gzip.decompress(base64.b64decode(record["gzip"])), self.raw)
        ref["sha256"] = "wrong"
        with self.assertRaisesRegex(ValueError, "disagree"):
            archive.html(directory, {NAME: self.packet}, report)

    def test_no_replay_samples_is_valid_but_missing_columns_are_not(self):
        for run in self.packet["runs"]:
            del run["samples"]
        self.packet["sample_columns"] = []
        reader.check_display(self.packet)
        for key, value in (("sample_columns", ["sent", "sent"]), ("sample_columns", ["status"])):
            with self.assertRaisesRegex(ValueError, "shape"):
                reader.check_display(dict(packet(), **{key: value}))

    def test_wrong_clock_unit_travel_or_notes_is_rejected(self):
        for key, value in (("m10", -1), ("received", float("nan")), ("wounded", 10.1),
                           ("entered", False), ("root", 3)):
            model = packet()
            model["runs"][1]["people"][0][key] = value
            with self.assertRaises(ValueError):
                reader.check_display(model)
        self.packet["runs"][0]["travel"] = [None]
        with self.assertRaisesRegex(ValueError, "travel"):
            reader.check_display(self.packet)
        with patch.object(audit, "git", return_value=b'name = "different"'):
            with self.assertRaisesRegex(ValueError, "notes"):
                reader.source(REV, self.packet)

    def test_do_not_replace_the_source(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "reviews.json"
            path.write_text("source")
            with self.assertRaises(ValueError):
                reader.write(path, "reader")
            alias = path.with_suffix(".html")
            alias.symlink_to(path)
            with self.assertRaises(ValueError):
                reader.write(alias, "reader")
            self.assertEqual(path.read_text(), "source")
