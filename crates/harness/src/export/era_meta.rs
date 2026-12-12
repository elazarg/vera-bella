//! `meta.era` and `meta.light` of a replay (render/SCHEMA.md).

/// `meta.era` and `meta.light` for a replay of another pack than 1944 or of a world not in
/// daylight (absent otherwise, so 1944 replays are unchanged): the pack id, and the ambient light
/// and flares (rb-core `Light`).
/// `scenario`: its name, for what only its file says (the UTC offset of its clock).
pub fn era_meta(w: &rb_core::World, scenario: &str) -> String {
    let id = &rb_sim::pack::current().pack.id;
    let mut m = String::new();
    if id != "1944" { m.push_str(&format!("\"era\":{},", super::json_str(id))); }
    if w.light.ambient != 1.0 || !w.light.flares.is_empty() || w.light.change.is_some() {
        let fl: Vec<String> = w.light.flares.iter().map(|f| format!("{{\"at\":[{:.1},{:.1}],\"from\":{:.1},\"until\":{:.1},\"radius_m\":{:.1},\"level\":{:.3}}}", f.at.x, f.at.y, f.from, f.until, f.radius_m, f.level)).collect();
        // Dawn or dusk (docs/23): the ambient level at t is rb-core `LightChange::at`.
        let ch = w.light.change.map_or(String::new(), |c| format!(",\"change\":{{\"from\":{:.4},\"to\":{:.4},\"from_s\":{:.1},\"to_s\":{:.1}}}", c.from, c.to, c.from_s, c.to_s));
        m.push_str(&format!("\"light\":{{\"ambient\":{:.3},\"flares\":[{}]{ch}}},", w.light.ambient, fl.join(",")));
    }
    // The sun at the start (docs/11 `sun`), when the scenario has one: true azimuth and
    // elevation, the bearing on the map (degrees clockwise from map +y) and the unit vector
    // toward it (map frame, z up). render/SCHEMA.md `meta.sun`.
    if let Some(sun) = &w.light.sun {
        let p = sun.at(w.t);
        // The place and the time, so a viewer can move it with the clock (rb-core `Sun::at`):
        // latitude, longitude, the Julian day (UT) at t = 0 and that instant as a UT date-time,
        // the map bearing of true north. (The scenario's local clock and UTC offset are not
        // kept by rb-core `Sun`: only their difference, in `jd0`.)
        // The zone time the sources use (V5): the scenario file's `sun.utc_offset_h` (rb-data
        // `SunDef`), which rb-core `Sun` folds into `jd0`; read from the file, absent if it has none.
        let off = super::look::scenario_table(scenario).and_then(|t| t.get("sun")).and_then(rb_data::Value::as_table).and_then(|s| s.get("utc_offset_h")).and_then(rb_data::Value::f64)
            .map_or(String::new(), |h| format!(",\"utc_offset_h\":{h}"));
        m.push_str(&format!("\"sun\":{{\"t\":{:.1},\"az_deg\":{:.2},\"el_deg\":{:.2},\"bearing_deg\":{:.2},\"dir\":[{:.4},{:.4},{:.4}],\"lat\":{:.5},\"lon\":{:.5},\"jd0\":{:.6},\"utc\":\"{}\",\"north_deg\":{:.2}{off}}},",
            w.t, p.az_deg, p.el_deg, p.map_bearing_deg, p.dir.x, p.dir.y, p.dir.z, sun.lat_deg, sun.lon_deg, sun.jd0, utc_of_jd(sun.jd0), sun.north_deg));
    }
    // Rain and ground (docs/23), when the scenario has weather.
    if w.weather != rb_core::world::Weather::default() {
        let g = match w.weather.ground { rb_core::world::Ground::Normal => "normal", rb_core::world::Ground::Dusty => "dusty", rb_core::world::Ground::Wet => "wet", rb_core::world::Ground::Mud => "mud" };
        m.push_str(&format!("\"weather\":{{\"rain_mm_h\":{:.2},\"ground\":\"{g}\"}},", w.weather.rain_mm_h));
    }
    m
}

/// A Julian day (UT) as an ISO date-time to the minute, "YYYY-MM-DDTHH:MMZ" (Meeus, ch. 7).
pub fn utc_of_jd(jd: f64) -> String {
    let j = jd + 0.5;
    let (z, f) = (j.floor(), j - j.floor());
    let a = if z < 2_299_161.0 { z } else { let al = ((z - 1_867_216.25) / 36_524.25).floor(); z + 1.0 + al - (al / 4.0).floor() };
    let b = a + 1524.0;
    let c = ((b - 122.1) / 365.25).floor();
    let d = (365.25 * c).floor();
    let e = ((b - d) / 30.6001).floor();
    let day = b - d - (30.6001 * e).floor();
    let month = if e < 14.0 { e - 1.0 } else { e - 13.0 };
    let year = if month > 2.0 { c - 4716.0 } else { c - 4715.0 };
    let mins = (f * 1440.0).round() as i64;
    let (day, mins) = if mins >= 1440 { (day + 1.0, mins - 1440) } else { (day, mins) };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}Z", year as i64, month as i64, day as i64, mins / 60, mins % 60)
}
