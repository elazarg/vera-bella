//! The observer's scorecard. One representation for the paired report and the viewer.
use rb_sim::drills::grounds::{Grounds, AMBER, PENALTY, PERIOD, START};
use std::fmt::Write;

pub(super) fn write_grounds(s: &mut String, grounds: &Grounds) {
    write!(s, r#","grounds":{{"course":"{:?}","paint":{},"start_s":{START},"penalty_s":{PENALTY},"period_ds":{PERIOD},"amber_ds":{AMBER},"lanes":["#,
        grounds.course, grounds.paint).unwrap();
    for (i, lane) in grounds.lanes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(r#"{"stations":["#);
        for (j, a) in lane.stations.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            write!(s, r#"{{"runner":{},"start":[{},{}],"board":[{},{}],"line":[{},{}],"briefing":"{:?}","offset_ds":{}}}"#,
                a.runner.0, a.start.x, a.start.y, a.board.x, a.board.y, a.line.x, a.line.y, a.briefing, a.offset).unwrap();
        }
        s.push_str(r#"],"records":["#);
        for (j, r) in lane.records.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            write!(s, r#"[{:.1},{},"{:?}"]"#, r.t, r.leg, r.mark).unwrap();
        }
        let finish = lane
            .finish()
            .map_or_else(|| "null".to_owned(), |t| format!("{t:.1}"));
        write!(
            s,
            r#"],"work_kj":{:.4},"finish_s":{finish}}}"#,
            lane.work_kj
        )
        .unwrap();
    }
    s.push_str("]}");
}
