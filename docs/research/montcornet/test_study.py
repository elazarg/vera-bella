"""Check the preserved measurements against the recordings shipped with the viewer."""
import csv
import gzip
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import study


def recording(seed):
    path = study.ROOT / f"render/examples/recordings/montcornet-s{seed}.json.gz"
    return json.loads(gzip.decompress(path.read_bytes()))


def table(name):
    with (study.HERE / name).open(encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file))


class MontcornetTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.repeat, cls.followup = study.groups()
        cls.seed1 = recording(1)

    def test_real_runs_include_unperforated_tanks_and_repeat_hits(self):
        for seed, hits, overflow, rounds, tanks, lost in [
            (1, 320, 37, 1, 1, 1), (2, 1146, 592, 0, 0, 0), (16, 355, 32, 11, 7, 7),
        ]:
            with self.subTest(seed=seed):
                group, i = (self.repeat, seed-1) if seed <= 4 else (self.followup, seed-5)
                d = recording(seed)
                summary, events, selected = study.inspect(group, i, d)
                self.assertEqual((summary["hits"], summary["beyond_detail"]), (hits, overflow))
                self.assertEqual((summary["perforations"], summary["tanks_perforated"],
                                  summary["tanks_lost"]), (rounds, tanks, lost))
                self.assertEqual(len(events), rounds+lost)
                controls = study.replay_controls(summary, events, selected, d["meta"]["build"])
                opening = controls["moments"][controls["opening"]]
                if lost:
                    self.assertEqual(opening["time"], summary["first_loss_s"])
                    self.assertEqual(opening["start"], summary["first_loss_s"]-4)
                else:
                    self.assertEqual(d["platforms"][opening["slot"]]["name"], "2e Cie 9")

    def test_each_report_event_opens_the_same_vehicle_and_clock_in_the_gallery(self):
        for seed in (1, 2, 3, 16, 20):
            case, i = (self.repeat, seed-1) if seed <= 4 else (self.followup, seed-5)
            d = recording(seed)
            summary, events, selected = study.inspect(case, i, d)
            controls = study.replay_controls(summary, events, selected, d["meta"]["build"])
            guided = study.guided_entry(dict(seed=seed), controls)
            opening = guided["opening"]
            cues = [opening, *opening["chapters"]]
            self.assertTrue(all(cue["paused"] and cue["veh"] == cue["followVeh"] for cue in cues))
            self.assertCountEqual([(cue["time_s"],cue["veh"]) for cue in cues],
                                  [(m["time"],m["slot"]) for m in controls["moments"]])
            self.assertEqual(opening["time_s"], summary["first_loss_s"] or 395)
            if seed == 3:
                self.assertIn("Driver #157 cannot walk", controls["moments"][-1]["note"])
            if seed == 16:
                self.assertEqual(len(cues), 18)

    def test_knockout_precedes_one_of_the_hits_in_seed_twelve(self):
        losses = {18:301.5}
        hit = dict(slot=18, event="perforation", range_m=161, shooter=97)
        for t, text in ((288.5, "13.0 s before"), (301.5, "same time"), (314.0, "12.5 s after")):
            self.assertIn(text, study.moment_note(dict(hit, time_s=t), losses))

    def test_wrong_pack_schedule_or_outcome_cannot_borrow_a_measurement(self):
        d = self.seed1
        for changes in [
            {"meta": dict(d["meta"], build="different")},
            {"meta": dict(d["meta"], pack_hash="different")},
            {"meta": dict(d["meta"], seed=2)},
            {"meta": dict(d["meta"], options=dict(d["meta"]["options"], lod=False))},
            {"duration": 1800}, {"stop": dict(d["stop"], at_limit=False)}, {"outcome": "Victory"},
        ]:
            with self.assertRaisesRegex(ValueError, "different"):
                study.inspect(self.repeat, 0, {**d, **changes})

    def test_ambiguous_roster_duplicate_loss_and_disagreement_are_rejected(self):
        d = self.seed1
        vehicles = d["platforms"].copy()
        vehicles[1] = dict(vehicles[1], name=vehicles[0]["name"])
        with self.assertRaisesRegex(ValueError, "inconsistent roster"):
            study.inspect(self.repeat, 0, dict(d, platforms=vehicles))
        ko = next(e for e in d["events2"] if e[4] == "2e Cie 2: knocked out")
        with self.assertRaisesRegex(ValueError, "duplicate knockout"):
            study.inspect(self.repeat, 0, dict(d, events2=d["events2"]+[ko]))
        for band, label in [(2, "C3"), (4, "C5")]:
            row = self.repeat["bands"][band]["evidence"]["seeds"][0]
            with patch.dict(row, value=9999), self.assertRaisesRegex(ValueError, label):
                study.inspect(self.repeat, 0, d)

    def test_full_detail_list_needs_an_exact_prefix_in_a_legacy_log(self):
        v = next(v for v in self.seed1["platforms"] if v["name"] == "1re Cie 7")
        legacy = dict(name=v["name"], hits=v["hits"])
        rows = [(h[0], h[1], h[9], h[10]) for h in v["hits"]]
        extra = (2300, 99, False, 40)
        logged = rows + [extra, extra]
        self.assertEqual(study.hit_records(legacy, logged), (logged, 2))
        with self.assertRaisesRegex(ValueError, "prefix"):
            study.hit_records(legacy, [extra] + rows)
        exact = dict(legacy, later_hits=[[2300, 99, "round", False, 40]]*2)
        self.assertEqual(study.hit_records(exact, logged), (logged, 2))
        with self.assertRaisesRegex(ValueError, "sequence"):
            study.hit_records(exact, logged[:-1])

    def test_snapshots_cannot_move_the_time_or_explain_a_loss_with_able_crew(self):
        d = self.seed1
        loss = dict(t=315.9, rule="no_able_crew", perforations=1, crew=[None, None])
        for bad in [dict(t=316), dict(perforations=2), dict(crew=[[158,"able"],None])]:
            vehicles = d["platforms"].copy()
            vehicles[19] = dict(vehicles[19], loss={**loss, **bad})
            with self.assertRaisesRegex(ValueError, "knockout"):
                study.inspect(self.repeat, 0, dict(d, platforms=vehicles))

    def test_capture_protects_files_that_cannot_be_verified(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(study, "SEEDS", [1]):
            path = Path(tmp) / "montcornet-s1.json"
            path.write_text("unrelated", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "incomplete"):
                study.capture(Path(__file__), Path(tmp), 1)
            path.with_suffix(".entry").write_text("{}", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "unverified"):
                study.capture(Path(__file__), Path(tmp), 1)
            self.assertEqual(path.read_text(encoding="utf-8"), "unrelated")

    def test_archived_tables_reconcile_each_seed_and_case(self):
        summaries = table("summary.csv")
        events = table("events.csv")
        self.assertEqual([int(s["seed"]) for s in summaries], list(study.SEEDS))
        self.assertEqual(len(events), 128)
        for s in summaries:
            seed = int(s["seed"])
            row = [e for e in events if int(e["seed"]) == seed]
            hits = [e for e in row if e["event"] == "perforation"]
            lost = [e for e in row if e["event"] == "knockout"]
            self.assertEqual(len(hits), int(s["perforations"]))
            self.assertEqual(len(lost), int(s["tanks_lost"]))
            self.assertEqual(len({e["slot"] for e in hits}), int(s["tanks_perforated"]))
            self.assertTrue(all(e["vehicle"].startswith("2e Cie ") and e["rule"] for e in lost))
            case, i = (self.repeat,seed-1) if seed <= 4 else (self.followup,seed-5)
            self.assertEqual(len(lost), case["bands"][2]["evidence"]["seeds"][i]["value"])
            self.assertEqual(len(hits), case["bands"][4]["evidence"]["seeds"][i]["observations"])
            if seed in (1, 2, 3, 16, 20):
                actual, history, _ = study.inspect(case, i, recording(seed))
                self.assertEqual(s, {k:str(v) for k,v in actual.items()})
                self.assertEqual(row, [{k:str(e.get(k,"")) for k in events[0]} for e in history])
        self.assertEqual([s["seed"] for s in summaries if int(s["lost_without_perforation"])], ["3","20"])
        self.assertEqual([s["seed"] for s in summaries if int(s["perforations_after_loss"])], ["12"])


if __name__ == "__main__":
    unittest.main()
