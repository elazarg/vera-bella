"""Regression checks for clock handling, missingness, and the two pinned snapshots."""
import unittest
import review


class Review(unittest.TestCase):
    def test_edges(self):
        rows = [dict(date=review.DATE, time=t) for t in
                ["06:14", "06:15", "06:44", "06:45", "15:45", "15:59", "16:00", ""]]
        rows += [dict(date=d, time="09:15") for d in ["", "1973-10-13"]]
        report = review.spread(rows)
        self.assertEqual(report["interval_starts"], ["06:15", "06:45", "15:45"])
        self.assertEqual(report["dated_target"], 8)
        self.assertEqual(report["dated_in_window"], 5)
        self.assertEqual(report["dated_outside_window"], 2)
        self.assertEqual(report["dated_without_clock"], 1)
        self.assertEqual(report["undated"], 1)
        for t in ["6:15", "04:60", "24:00", "00:00+"]:
            with self.assertRaises(ValueError):
                review.minutes(t)

    def test_journal_disagreements(self):
        r = review.journals()
        self.assertEqual(r["review_pages"], [3, 6, 20, 22, 25, 33])
        self.assertEqual(r["clock_agreements"] + r["both_blank"] + len(r["review_pages"]), 34)
        self.assertEqual(r["union"]["intervals"], r["agreements_only_intervals"])
        self.assertEqual(r["union"]["intervals"], 14)
        self.assertEqual(r["operations"]["dated_target"], 4)
        self.assertEqual(r["operations"]["undated"], 4)

    def test_no_external_score_from_siblings(self):
        data = review.report()
        self.assertIsNone(data["comparison"]["transfer_score"])
        self.assertEqual(data["comparison"]["missing_parties"], ["egypt"])
        self.assertEqual(data["historical_held_out"]["families"], ["valley"])
        self.assertFalse(data["historical_held_out"]["without_recorded_fit"])
        self.assertNotEqual(data["model"], data["archived"]["revision"])
        saved = list(data["archived"]["results"].values())
        for role, total, met in [("held_out", 7, 2), ("fitted", 5, 4)]:
            self.assertEqual(sum(r[role]["checks"] for r in saved), total)
            self.assertEqual(sum(r[role]["met"] for r in saved), met)
            self.assertEqual(sum(r[role]["absent"] for r in saved), 0)
        for results in data["definition_counts"].values():
            for fields in results.values():
                self.assertEqual(fields["checks"], fields["absent"])


if __name__ == "__main__":
    unittest.main()
