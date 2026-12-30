//! Record the view available when a controller asks to surrender. The
//! event log alone cannot tell us what this person could see, and a
//! nearby enemy in a replay need not have been seen at all.
use crate::export::json_str;
use rb_core::control::{Act, Controller, Observation};
use rb_core::ports::Percept;
use rb_core::{Side, V2};
use std::fmt::Write;
use std::sync::{Arc, Mutex};

type Requests = Vec<(f64, u32, String)>;

#[derive(Default)]
pub(super) struct Views(Arc<Mutex<Requests>>);

impl Views {
    pub(super) fn attach(sim: &mut rb_sim::Sim) -> Self {
        let log = Self::default();
        sim.controllers = std::mem::take(&mut sim.controllers)
            .into_iter()
            .map(|inner| {
                let rows = Arc::clone(&log.0);
                let mut last_move = None;
                crate::observer::observe(inner, move |obs, ctrl, acts| {
                    for act in acts {
                        match act {
                            Act::Move { to, .. } => last_move = Some((obs.t, *to)),
                            Act::Surrender => {
                                let row = view(obs, ctrl, last_move);
                                rows.lock().unwrap().push((obs.t, obs.me.id.0, row));
                            }
                            _ => {}
                        }
                    }
                })
            })
            .collect();
        log
    }

    pub(super) fn write(&self, out: &mut String) {
        // A worker can finish later than a higher numbered neighbour.
        let mut requests = self.0.lock().unwrap();
        requests.sort_by(|(t, a, _), (u, b, _)| t.total_cmp(u).then_with(|| a.cmp(b)));
        out.push_str(r#","surrender_views":["#);
        for (i, (_, _, row)) in requests.iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            out.push_str(row);
        }
        out.push(']');
    }
}

fn point(p: V2) -> String {
    format!("[{:.6},{:.6}]", p.x, p.y)
}

fn opponents(percepts: &[Percept], side: Side, at: V2) -> String {
    let mut result = String::new();
    for percept in percepts {
        let Percept::Saw {
            key,
            side: Some(other),
            down: false,
            pos,
            cues,
            ..
        } = percept
        else {
            continue;
        };
        if *other == side {
            continue;
        }
        if !result.is_empty() {
            result.push(',');
        }
        // Keep the unrounded range used in the strict distance test.
        write!(
            result,
            r#"{{"key":{},"pos":{},"range_m":{},"display":"{:?}"}}"#,
            key.0,
            point(*pos),
            at.dist(*pos),
            cues.display
        )
        .unwrap();
    }
    result
}

fn view(obs: &Observation, ctrl: &dyn Controller, movement: Option<(f64, V2)>) -> String {
    let p = obs.me;
    let last_move = movement.map_or_else(
        || "null".to_owned(),
        |(t, to)| {
            // What the ordinary clamp would do. The request can be refused.
            format!(
                r#"{{"t":{t:.6},"to":{},"clamped":{}}}"#,
                point(to),
                point(obs.map.clamp(to))
            )
        },
    );
    let goal = p.moving_to.map_or_else(|| "null".to_owned(), point);
    format!(
        r#"{{"t":{:.6},"person":{},"pos":{},"nerve":"{:?}","reason":{},"goal":{goal},"last_move":{last_move},"seen":[{}]}}"#,
        obs.t,
        p.id.0,
        point(p.pos),
        p.nerve,
        json_str(ctrl.reason()),
        opponents(obs.percepts, p.side, p.pos)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::belief::ContactKey;
    use rb_core::person::Posture;
    use rb_core::ports::{Display, PersonCues};

    #[test]
    fn keep_seen_opponents_who_are_not_down_including_flight() {
        let saw = |i, side, down, display| Percept::Saw {
            key: ContactKey(i),
            side,
            down,
            pos: V2::new(0., f64::from(i)),
            err_m: 1.,
            firing: false,
            posture: Posture::Standing,
            class: None,
            cues: PersonCues {
                display,
                ..Default::default()
            },
        };
        let them = Some(Side(1));
        let records = [
            saw(3, them, false, Display::Fleeing),
            saw(1, Some(Side(0)), false, Display::None),
            saw(4, them, true, Display::None),
            saw(5, None, false, Display::None),
            saw(2, them, false, Display::Cowering),
        ];
        assert_eq!(
            opponents(&records, Side(0), V2::ZERO),
            concat!(
                r#"{"key":3,"pos":[0.000000,3.000000],"range_m":3,"display":"Fleeing"},"#,
                r#"{"key":2,"pos":[0.000000,2.000000],"range_m":2,"display":"Cowering"}"#
            )
        );
    }

    #[test]
    fn concurrent_results_follow_simulated_time_then_roster() {
        let log = Views::default();
        let mut out = String::new();
        log.write(&mut out);
        assert_eq!(out, r#","surrender_views":[]"#);
        *log.0.lock().unwrap() = vec![
            (2., 3, "3".into()),
            (1., 4, "4".into()),
            (2., 1, "1".into()),
        ];
        out.clear();
        log.write(&mut out);
        assert_eq!(out, r#","surrender_views":[4,1,3]"#);
    }
}
