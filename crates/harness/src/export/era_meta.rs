//! `meta.era` and `meta.light` of a replay (render/SCHEMA.md).

/// `meta.era` and `meta.light` for a replay of another pack than 1944 or of a world not in
/// daylight (absent otherwise, so 1944 replays are unchanged): the pack id, and the ambient light
/// and flares (rb-core `Light`).
pub fn era_meta(w: &rb_core::World) -> String {
    let id = &rb_sim::pack::current().pack.id;
    let mut m = String::new();
    if id != "1944" { m.push_str(&format!("\"era\":\"{}\",", id.replace('\\', "\\\\").replace('"', "'"))); }
    if w.light.ambient != 1.0 || !w.light.flares.is_empty() {
        let fl: Vec<String> = w.light.flares.iter().map(|f| format!("{{\"at\":[{:.1},{:.1}],\"from\":{:.1},\"until\":{:.1},\"radius_m\":{:.1},\"level\":{:.3}}}", f.at.x, f.at.y, f.from, f.until, f.radius_m, f.level)).collect();
        m.push_str(&format!("\"light\":{{\"ambient\":{:.3},\"flares\":[{}]}},", w.light.ambient, fl.join(",")));
    }
    m
}
