//! `meta.era` and `meta.light` of a replay (render/SCHEMA.md).

/// `meta.era` and `meta.light` for a replay of another pack than 1944 or of a world not in
/// daylight (absent otherwise, so 1944 replays are unchanged): the pack id, and the ambient light
/// and flares (rb-core `Light`).
pub fn era_meta(w: &rb_core::World) -> String {
    let id = &rb_sim::pack::current().pack.id;
    let mut m = String::new();
    if id != "1944" { m.push_str(&format!("\"era\":{},", super::json_str(id))); }
    if w.light.ambient != 1.0 || !w.light.flares.is_empty() || w.light.change.is_some() {
        let fl: Vec<String> = w.light.flares.iter().map(|f| format!("{{\"at\":[{:.1},{:.1}],\"from\":{:.1},\"until\":{:.1},\"radius_m\":{:.1},\"level\":{:.3}}}", f.at.x, f.at.y, f.from, f.until, f.radius_m, f.level)).collect();
        // Dawn or dusk (docs/23): the ambient level at t is rb-core `LightChange::at`.
        let ch = w.light.change.map_or(String::new(), |c| format!(",\"change\":{{\"from\":{:.4},\"to\":{:.4},\"from_s\":{:.1},\"to_s\":{:.1}}}", c.from, c.to, c.from_s, c.to_s));
        m.push_str(&format!("\"light\":{{\"ambient\":{:.3},\"flares\":[{}]{ch}}},", w.light.ambient, fl.join(",")));
    }
    // Rain and ground (docs/23), when the scenario has weather.
    if w.weather != rb_core::world::Weather::default() {
        let g = match w.weather.ground { rb_core::world::Ground::Normal => "normal", rb_core::world::Ground::Dusty => "dusty", rb_core::world::Ground::Wet => "wet", rb_core::world::Ground::Mud => "mud" };
        m.push_str(&format!("\"weather\":{{\"rain_mm_h\":{:.2},\"ground\":\"{g}\"}},", w.weather.rain_mm_h));
    }
    m
}
