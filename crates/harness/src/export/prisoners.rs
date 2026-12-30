//! Both a personal decision and a captor reaching a casualty produce
//! Surrendered. The kernel's capture path also writes a second, adjacent
//! entry in the same tick. Keep the two existing events and their order
//! intact for fingerprints and the historical prisoner count.
use rb_core::{events::Event, PersonId};
use std::fmt::Write;

pub(crate) fn captor(events: &[Event], index: usize) -> Option<PersonId> {
    let Event::Surrendered { t, who } = events.get(index)? else { return None };
    let Event::Note { t: at, who: Some(person), text } = events.get(index + 1)? else { return None };
    if who != person || t != at { return None }
    text.strip_prefix("taken prisoner by #")?.parse().ok().map(PersonId)
}

/// Identical optional table for the chronology and the replay. A null
/// captor means Act::Surrender. Older files lack the distinction entirely.
pub(crate) fn write_prisoners(out: &mut String, events: &[Event]) {
    let mut first = true;
    for (i, e) in events.iter().enumerate() {
        let Event::Surrendered { t, who } = e else { continue };
        if first { out.push_str(r#","prisoners":["#); first = false; }
        else { out.push(','); }
        let by = captor(events, i).map_or_else(|| "null".to_owned(), |p| p.0.to_string());
        write!(out, r#"{{"t":{t:.6},"person":{},"captor":{by}}}"#, who.0).unwrap();
    }
    if !first { out.push(']'); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_clock_different_routes_into_the_prisoner_count() {
        let event = |i| Event::Surrendered { t: 15.0, who: PersonId(i) };
        let note = |t, i, text: &str| Event::Note { t, who: Some(PersonId(i)), text: text.into() };
        let label = "taken prisoner by #0";
        let events = vec![event(1), event(2), note(15.0, 2, label)];
        let mut json = String::new();
        write_prisoners(&mut json, &[]);
        assert!(json.is_empty());
        write_prisoners(&mut json, &events);
        assert_eq!(json, r#","prisoners":[{"t":15.000000,"person":1,"captor":null},{"t":15.000000,"person":2,"captor":0}]"#);
        assert_eq!(captor(&events, 1), Some(PersonId(0)));
        for wrong in [note(16.0, 2, label), note(15.0, 1, label), note(15.0, 2, "horse: fallen")] {
            assert_eq!(captor(&[event(2), wrong], 0), None);
        }
        assert_eq!(captor(&[event(1)], 0), None);
    }
}
