"""Keep unit claims, observed positions, spoken words and physical incidents distinct."""
from copy import deepcopy
from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).resolve().parent
study = runpy.run_path(str(HERE / "study.py"))
collect = runpy.run_path(str(HERE / "collect.py"))
survey = runpy.run_path(str(HERE / "contacts.py"))


class Observations(unittest.TestCase):
    def test_incidents_are_not_unique_people_or_exclusive_losses(self):
        trial = dict(scenario="test", seed=2, companies=[1,2], units=["Staff","G","L"],
                     people=[[0,0],[0,1],[0,1],[0,2],[1,4]],
                     incidents=[[50,"ridden",0],[60,"fall",3],[90,"ridden",2],
                                [93,"ridden",2],[100,"prisoner",2],[220,"prisoner",3]],
                     prisoners=[dict(t=100, person=2, captor=4),
                                dict(t=220, person=3, captor=None)])
        g, light, staff = study["company_rows"](trial, 100)
        self.assertEqual((g["strength"], g["ride_down_events"], g["ridden_down"]), (2,2,1))
        self.assertEqual((g["prisoners"], g["both"], g["captured_casualties"]), (1,1,1))
        self.assertEqual((light["ridden_down"], light["prisoners"]), (0,0))
        self.assertEqual((staff["strength"], staff["ridden_down"]), (1,1))
        self.assertEqual(list(study["company_rows"](trial, 220))[1]["personal_surrenders"], 1)
        with self.assertRaisesRegex(ValueError, "duplicate company"):
            list(study["company_rows"](dict(trial, companies=[1,1]), 220))

    def test_detection_is_distinct_from_recognising_a_rider(self):
        replay = dict(moments=[[0, "sight", 0, 0, 1, None, None, 100]], ebel=[
            1, 0, 1, 1, 10, 20, 0, 12,   # live, side unknown
            2, 0, 1, 33, 11, 20, 2, 11,  # side known
            3, 0, 1, 57, 12, 20, 3, 10,  # through a report
            4, 0, 1, 51, 13, 20, 4, 9,   # sound only
            5, 1, 0, 49, 14, 20, 5, 8,   # other side
            6, 0, 1, 49, 15, 20, 6, 7,   # live, side and mount
        ])
        self.assertEqual(collect["contact"](replay, [0,1]), {
            "detection":[0,0,1], "first_mark":[1,1], "identified":[6,0,1]})
        self.assertEqual(collect["contact"]({"moments":[]}, [0,1]), {
            "detection":None, "first_mark":None, "identified":None})
        replay["ebel"].pop()
        with self.assertRaisesRegex(ValueError, "incomplete contact"):
            collect["contact"](replay, [0,1])

    def test_one_word_many_listeners(self):
        msg = dict(id=1, t=0, ch="shout", to="U1", text="Voice shout → Unit(1): Code 11", **{"from":0})
        replay = dict(msgs=[msg,dict(msg, id=2, t=5),dict(msg, id=3, text="Code 110")], trace=[
            [.5,"recv",1,1,0,"a"],[.5,"recv",2,1,1,"a"],[.5,"recv",3,1,0,"o"],
            [1,"recv",4,1,2,"a"],[5.5,"recv",4,2,0,"a"]])
        self.assertEqual(collect["commands"](replay,[0]*5), [
            dict(t=0, sender=0, to="U1", id=1, heard=[[.5,1,0],[.5,2,1],[1,4,2]])])

    def test_repeat_strikes_and_late_events(self):
        replay = dict(events2=[
            [200,"horse",1,-1,"A: ridden down at 3.2 m/s (in his place in square)"],
            [201,"horse",1,-1,"A: rider falls from the saddle"],
            [400,"horse",1,-1,"A: ridden down at 4.3 m/s (broken)"],
            [500,"horse",2,-1,"B: colour of the 69th taken"],
            [600,"horse",2,-1,"B: struck by a falling horse at 2.0 m/s (in the ranks)"],
            [600,"surrender",3,-1,"C gives himself up"],
            [601,"surrender",1,-1,"A gives himself up"]])
        events = collect["incidents"](replay,[0,0,0,1])
        data = dict(scenario="fixture", seed=2, people=[[0,1],[0,1],[0,2],[1,3]],
                    formation=[[120,1,"square_forming"],[122,1,"square"],[125,1,""],[600,1,"square"]],
                    companies=[1,2], detection=[0,1,3], identified=None, incidents=events,
                    strikes=collect["strikes"](replay,[0,0,0,1]),
                    prisoners=[dict(t=601, person=1, captor=3, mounted=True, first_wound=450, death=700)])
        row = study["metrics"](data,600)
        self.assertEqual((row["ride_down_events"],row["distinct_ridden_down"],row["falling_horse_events"]),
                         (2,1,1))
        self.assertEqual((row["first_detection_s"],row["first_identified_mounted_mark_s"]), (0,None))
        self.assertEqual((row["companies_ever_in_square"],row["colours_taken"],row["prisoners"]),
                         (1,1,0))
        self.assertEqual((row["ridden_in_place"], row["repeated_within_one_second"]), (1, 0))
        self.assertEqual(collect["focus"](data["strikes"]),1)
        end = study["metrics"](data,1800)
        self.assertEqual((end["prisoners"], end["personal_surrenders"], end["captured_casualties"]), (1,0,1))
        self.assertEqual((end["captor_observed_mounted"], end["prisoners_dead"], end["prisoners_wound_or_death"]), (1,1,1))
        self.assertEqual(study["metrics"](data,650)["prisoners_dead"],0)
        table = study["incidents_table"]({"runs":[data]})
        self.assertIn("fixture,2,601,1,capture,,,3,True,450,700",table)

    def test_count_prisoners_by_injury_time_at_the_cutoff(self):
        people = [[0, 1]]*5
        # Already wounded, same tick, later wound, death alone, no wound.
        log = [dict(t=10, person=i, first_wound=wound, death=death,
                    captor=None, mounted=None)
               for i, (wound, death) in enumerate([(9, 14), (10, None), (12, None),
                                                   (None, 13), (None, None)])]
        data = dict(scenario="fixture", seed=1, people=people, formation=[],
                    companies=[], incidents=[], strikes=[], prisoners=log,
                    detection=None, identified=None)
        def counts(t):
            r = study["metrics"](data,t)
            return [r["prisoners"], r["prisoners_wounded_before"], r["prisoners_wounded_same_tick"],
                    r["prisoners_first_wounded_later"], r["prisoners_wound_or_death"], r["prisoners_dead"]]
        self.assertEqual(counts(9), [0,0,0,0,0,0])
        self.assertEqual(counts(10), [5,1,1,0,2,0])
        self.assertEqual(counts(13), [5,1,1,1,4,1])
        self.assertEqual(counts(14), [5,1,1,1,4,2])

    def test_detailed_log_must_match_both_sides_including_adjacent_captor_notes(self):
        run = dict(build="rev",pack="demo",hash="hash",options={},end_s=100,end="TimeLimit",
                   people=[dict(wounded=None),dict(wounded=15),dict(wounded=None)])
        replay = dict(persons=[dict(side=i==0) for i in range(3)],
                      hstat=[[5,0,0,0,1],[90,0,0,0,0]],
                      events2=[[50,"surrender",1,-1,"A gives himself up"],
                               [50,"surrender",2,-1,"B gives himself up"],
                               [60,"died",1,-1,"A died"],
                               [80,"surrender",0,-1,"C gives himself up"]])
        raw = """# build rev · pack demo hash
# options-json {}
   0:50.0  SURRENDER A gives himself up
   0:50.0  NOTE    taken prisoner by #0
   0:50.0  SURRENDER B gives himself up
   1:20.0  SURRENDER C gives himself up
  outcome: TimeLimit after 100 s""".encode()
        self.assertEqual(collect["log_prisoners"](raw,run,replay),[
            dict(t=50,person=1,captor=0,mounted=True,first_wound=15,death=60),
            dict(t=50,person=2,captor=None,mounted=None,first_wound=None,death=None)])
        for wrong in (raw.replace(b"#0",b"#2"), raw.replace(b"50.0  NOTE",b"50.1  NOTE"),
                      raw.replace(b"B gives",b"A gives"), raw.replace(b"rev",b"bad"),
                      raw.replace(b"1:20.0",b"1:20.1"),raw.replace(b"SURRENDER C",b"MISSING C"),
                      raw.replace(b"   0:50.0  NOTE",b"intervening event\n   0:50.0  NOTE")):
            with self.assertRaises(ValueError):
                collect["log_prisoners"](wrong,run,replay)

    def test_repeating_an_impact_on_the_same_person_within_one_second(self):
        hits = [[150,"ridden",3,5.1,"in the ranks"], [150,"ridden",2,1.0,"in the ranks"],
                [150.1,"ridden",3,2.5,"broken"], [152,"ridden",2,2.0,"broken"]]
        data = dict(scenario="fixture",seed=1,formation=[],companies=[],people=[[0,1]]*4,
                    incidents=[r[:3] for r in hits],strikes=hits,prisoners=[],
                    detection=None,identified=None)
        self.assertEqual(collect["focus"](hits),2)
        self.assertEqual(study["metrics"](data,600)["repeated_within_one_second"],1)

    def test_repeats_by_one_horse_and_two_horses_use_the_previous_ride_down(self):
        rows = [(150,0,4,False), (150,1,6,False), (150.2,0,6,True),
                (150.6,0,4,False), (151.6,0,6,False), (152.01,1,6,False)]
        hits = [[t,"fall" if fall else "ridden",who,4,"in the ranks"] for t,who,_,fall in rows]
        contacts = [dict(t=t,person=who,rider=by,falling=fall,reloading=who==0) for t,who,by,fall in rows]
        trial = dict(scenario="test",seed=1,people=[[0,1]]*3,formation=[],companies=[],
                     incidents=[h[:3] for h in hits], strikes=hits,contacts=contacts,prisoners=[],
                     detection=None, identified=None)
        result = study["metrics"](trial,160)
        self.assertEqual((result["repeated_within_one_second"],result["same_horse_within_one_second"],
                          result["other_horse_within_one_second"],result["ridden_while_reloading"]),(2,1,1,3))
        self.assertEqual(study["metrics"](trial,151)["other_horse_within_one_second"],0)

    def test_prone_boundaries_and_a_standing_contact_can_agree(self):
        observed = dict(t=500.5,person=1,rider=7,falling=False,reloading=True,posture="Standing",
                        speed_m_s=4.38,facing_offset_rad=1.5)
        state = dict(t=500.5,posture="Prone",activity="reloading",busy_until_s=506.95)
        command = dict(t=500.5,posture="Prone",requests=[dict(kind="posture",to="Standing")])
        trace = dict(person=1,samples=[dict(state,t=0,posture="Standing"),state,dict(state,t=501,posture="Standing")],
                     decisions=[command],refusals=[dict(kind="posture",t=501,why="busy")])
        row, = survey["inspect_ticks"]([observed],trace)
        self.assertEqual([row[k] for k in ("before","observed","requested","refused","at_impact","after")],
                         ["Prone","Prone","Standing","","Standing","Prone"])
        self.assertIn("506.95",survey["ticks_table"]([row]))
        trace["decisions"]=[]
        row, = survey["inspect_ticks"]([observed],trace)
        self.assertEqual(row["requested"],"")
        self.assertIsNone(row["observed"])

    def test_inspection_keeps_every_earlier_replay_field_and_event_order(self):
        old = dict(meta=dict(build="prev",seed=2),frames=[1,2,3],
                   events2=[[1,"horse",2,-1,"horse"],[5,"surrender",1,-1,"prisoner"]])
        replay = dict(old,meta=dict(old["meta"],build="next"),horse_contacts=[],
                      events2=[old["events2"][0],[5,"surrender",1,0,"A taken prisoner by B"]])
        prisoners=[dict(t=5,person=1,captor=0)]
        survey["compare_replays"](old,replay,prisoners)
        for changed in (dict(meta=dict(seed=1,build="next")),dict(frames=[1,3]),
                        dict(events2=list(reversed(replay["events2"]))),dict(extra=True)):
            with self.assertRaises(ValueError):
                survey["compare_replays"](old,dict(replay,**changed),prisoners)

    def test_line_sample_is_after_events_on_the_tick_and_counts_the_union(self):
        events = [[0,"nerve",2,-1,"French is Broken"], [.5,"nerve",0,-1,"A is Broken"],
                  [1,"surrender",0,-1,"A surrenders"], [2,"nerve",1,-1,"B is Broken"],
                  [2.5,"nerve",0,-1,"A is Steady"], [2.5,"nerve",1,-1,"B is Steady"]]
        self.assertEqual(collect["line_probes"](events, [0,0,1], 4), [
            [0,0,0,0], [1,1,1,1], [2,2,2,1], [3,1,0,1]])
        with self.assertRaisesRegex(ValueError,"nerve state"):
            collect["line_probes"]([[1,"nerve",0,-1,"A changed"]], [0], 2)

    def test_time_ties_use_the_earliest_groups_of_personal_surrenders(self):
        records = [dict(person=i, t=t, captor=None) for i, t in enumerate([3,3,16,16,17,17])]
        records += [dict(person=6, t=17, captor=0)]
        self.assertEqual(collect["group_times"](records,17), set(range(1,18)))
        self.assertEqual(collect["group_times"](records[1:3],17), set())
        self.assertNotIn(18, collect["group_times"](records,20))

    def test_snapshots_match_the_packet_through_the_last_key(self):
        sample = dict(persons=[{}], meta=dict(track_err_m=.3), frames2=[
            dict(t=1,p=[0,10,40,0,0,1]),dict(t=301,p=[0,60,-30,0,8 | (3<<4),0])])
        frames = collect["positions"](sample,[1,151,301])
        self.assertEqual([f["xy"] for f in frames],[[10,40,0],[40,25,0],[70,10,2]])
        self.assertEqual([f["nerve"] for f in frames], ["0","0","3"])
        data = dict(frames=frames,seed=1,scenario="case",people=[[0,0]],end=301,
                    incidents=[],formation=[],prisoners=[],strikes=[],focus=None,replay_sha256="same")
        run = dict(replay_sha256="same",people=[{}],end_s=301,options=dict(scenario="case",seed=1),
                   samples=[dict(t=301,people=[[7,0,"down"]])])
        study["verify"](data,run)
        for i, v in enumerate((135,106,0)):
            altered = deepcopy(data)
            altered["frames"][-1]["xy"][i] = v
            with self.assertRaisesRegex(ValueError,"mismatch"):
                study["verify"](altered,run)
        with self.assertRaisesRegex(ValueError, "differ"):
            study["verify"](dict(data,replay_sha256="other"),run)


if __name__ == "__main__":
    unittest.main()
