//! Event detail shared by the replay and chronology. The original notes
//! round speeds, lack a rider ID and describe a person's square position
//! without preserving his actual posture at the instant he was struck.
use rb_sim::kernel::cavalry::HorseContact;
use std::fmt::Write;

pub(crate) fn write_contacts(out: &mut String, hits: &[HorseContact]) {
    if hits.is_empty() {
        return;
    }
    out.push_str(r#","horse_contacts":["#);
    for (i, hit) in hits.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(
            out,
            concat!(
                r#"{{"t":{:.6},"person":{},"rider":{},"falling":{},"speed_m_s":{:.6},"posture":"{:?}","#,
                r#""reloading":{},"in_square":{},"broken":{},"person_at":[{:.6},{:.6}],"#,
                r#""horse_at":[{:.6},{:.6}],"facing_offset_rad":{:.9}}}"#
            ),
            hit.t, hit.person.0, hit.rider.0, hit.falling, hit.speed_m_s, hit.posture,
            hit.reloading, hit.in_square, hit.broken, hit.person_at.x, hit.person_at.y,
            hit.horse_at.x, hit.horse_at.y, hit.facing_offset_rad,
        )
        .unwrap();
    }
    out.push(']');
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::{person::Posture, PersonId, V2};

    #[test]
    fn consecutive_contacts_identify_each_horse_and_preserve_the_unrounded_speed() {
        let hit = HorseContact {
            t: 3.1,
            person: PersonId(2),
            rider: PersonId(0),
            falling: false,
            speed_m_s: 4.01425,
            posture: Posture::Standing,
            reloading: true,
            in_square: true,
            broken: false,
            person_at: V2::new(5.0, 4.0),
            horse_at: V2::new(4.0, 4.0),
            facing_offset_rad: 2.1,
        };
        let fall = HorseContact {
            t: 3.2,
            rider: PersonId(4),
            falling: true,
            ..hit
        };
        let mut out = String::new();
        write_contacts(&mut out, &[]);
        assert!(out.is_empty());
        write_contacts(&mut out, &[hit, fall]);
        assert!(out.starts_with(r#","horse_contacts":[{"t":3.100000,"person":2,"rider":0,"falling":false,"speed_m_s":4.014250"#));
        assert!(out.contains(
            r#""facing_offset_rad":2.100000000},{"t":3.200000,"person":2,"rider":4,"falling":true"#
        ));
        assert!(out.ends_with("}]"));
    }
}
