"""Small hand-built records plus corruption tests on a real run when supplied."""
import json
import os
from pathlib import Path
import unittest

from audit import audit, check_requests, manifest, travel


class Stops(unittest.TestCase):
    def setUp(self):
        self.legs = [
            dict(start=0, stop=10, to=[20, 0], points=[[0, 0], [20, 0]]),
            dict(start=10, stop=20, to=[0, 0], points=[[20, 0], [0, 0]])]
        self.duty = dict(transferTo=None, start=0, turn=10, end=20)

    def check_leg(self):
        return travel(self.duty, self.legs, "Truck", [0, 0], [0, 0], [20, 0], "Entity")

    def test_stop_after_the_claimed_delivery(self):
        self.assertEqual(self.check_leg(), [0, 0])
        self.legs[0]["stop"] = 10.5
        self.assertRaises(AssertionError, self.check_leg)

    def test_no_teleport_between_legs(self):
        self.legs[1]["points"][0] = [10, 0]
        self.assertRaises(AssertionError, self.check_leg)

    def test_onward_load_and_arrival(self):
        case = dict(times=[0, 60, 140, 140, 260, 320, 900])
        assignments = dict(Aid=dict(start=0, turn=100), Aid_bay=dict(stop=52, points=[[0, 0]]),
                           Bearer=dict(start=60, turn=100, end=140), Bearer_bay=dict(points=[[0, 3]]),
                           Intake=dict(start=140, turn=260), Ambulance=dict(start=320, turn=480, cases=[0, 1]),
                           Shuttle=dict(start=540, turn=900, cases=[0, 1]))
        manifest(case, assignments, True)
        case["times"][-1] = 480
        self.assertRaises(AssertionError, manifest, case, assignments, True)
        case["times"][-1] = 900
        assignments["Shuttle"]["cases"] = [0]
        self.assertRaises(AssertionError, manifest, case, assignments, True)


class Requests(unittest.TestCase):
    def setUp(self):
        reports = [dict(company=i % 4, at=i * 60, arrived=i * 60 + 10, accepted=True,
                        awaitingRide=4, promised=i % 4 == 2) for i in range(9)]
        # The first confirming report is lost. HQ repeats the request once.
        reports[2].update(accepted=False, arrived=None)
        requests = [dict(paper=i, sent=i * 60 + 10, arrived=i * 60 + 20) for i in (0, 4)]
        self.p = dict(reports=reports, field=dict(case="loan"),
                      loan={"from": 2, "to": 0, "travel": 480, "requests": requests, "accepted": 20})
        check_requests(self.p)

    def test_duplicate_or_missing_retry(self):
        requests = self.p["loan"]["requests"]
        requests.append(requests[0].copy())
        self.assertRaises(AssertionError, check_requests, self.p)
        del requests[1:]
        self.assertRaises(AssertionError, check_requests, self.p)

    def test_delivered_confirmation_suppresses_retry(self):
        self.p["reports"][2].update(accepted=True, arrived=130)
        self.assertRaises(AssertionError, check_requests, self.p)
        self.p["loan"]["requests"].pop()
        check_requests(self.p)

    def test_lost_request_cannot_produce_a_promise(self):
        self.p["loan"]["requests"][0]["arrived"] = None
        self.p["loan"]["accepted"] = 260
        self.assertRaises(AssertionError, check_requests, self.p)
        self.p["reports"][2]["promised"] = False
        check_requests(self.p)


@unittest.skipUnless(os.getenv("FIELD_RUNS"), "set FIELD_RUNS to the compact run directory")
class Ledger(unittest.TestCase):
    def setUp(self):
        self.p = json.loads((Path(os.environ["FIELD_RUNS"]) / "relay-1-entity.json").read_bytes())
        audit(self.p, "compact")

    def test_contradictory_loan_histories(self):
        path = Path(os.environ["FIELD_RUNS"]) / "loan-1-timetable.json"
        p = json.loads(path.read_bytes())
        audit(p, "compact")
        req = p["loan"]["requests"]
        slip = max((r for r in p["reports"] if r["company"] == 2 and r["accepted"]
                    and r["arrived"] < req[0]["sent"]), key=lambda r: r["at"])
        slip["promised"] = True
        self.assertRaises(AssertionError, audit, p, "compact")
        slip["promised"] = False
        req.append(req[0].copy())
        self.assertRaises(AssertionError, audit, p, "compact")

    def test_wrong_signature(self):
        self.p["reports"][60]["author"] = self.p["reports"][56]["author"]
        self.assertRaises(AssertionError, audit, self.p, "compact")

    def test_missing_receipt(self):
        i = next(d["paper"] for d in self.p["duties"] if d["paper"] is not None)
        self.p["reports"][i].update(arrived=None, accepted=False)
        self.assertRaises(AssertionError, audit, self.p, "compact")

    def test_dropped_commitment(self):
        self.p["frames"][60]["road"] -= 16
        self.p["frames"][60]["stock"][4] += 16
        self.assertRaises(AssertionError, audit, self.p, "compact")

    def test_wrong_seat(self):
        place = next(b for b in self.p["field"]["places"] if b["seats"])
        place["seats"].reverse()
        self.assertRaises(AssertionError, audit, self.p, "compact")


if __name__ == "__main__":
    unittest.main()
