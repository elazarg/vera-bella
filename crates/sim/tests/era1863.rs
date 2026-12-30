//! A separate process selects the 1863 pack. Two wings may share the
//! same organisation but must be distinguishable all the way down to the
//! company in the roster and the replay.
use rb_sim::scenario::{find, ScenarioConfig};
use std::collections::HashSet;

#[test]
fn formed_wings_keep_their_names_and_the_pack_keeps_its_defaults() {
    let sc = find("gettysburg-angle").unwrap();
    rb_sim::pack::select_for(&sc).unwrap();
    let world = (sc.build)(&ScenarioConfig::default(), &(sc.terrain)());
    assert_eq!(world.sides.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Union", "Confederate"]);
    let names: HashSet<_> = world.units.iter().map(|u| &u.name).collect();
    assert_eq!(names.len(), world.units.len());
    for (name, count) in [
        ("Union wall line", 6),
        ("Union refused flank", 2),
        ("Confederate left at the pike", 5),
        ("Confederate right at the pike", 5),
    ] {
        let wing = world.units.iter().find(|u| u.name == name).unwrap();
        assert_eq!(wing.children.len(), count);
        for &id in &wing.children {
            let company = world.unit(id);
            assert!(company.name.starts_with(name), "{}", company.name);
            assert_eq!(company.parent, Some(wing.id));
            assert_eq!(company.side, wing.side);
        }
    }
    let original = find("little-round-top-1863").unwrap();
    let earlier = (original.build)(&ScenarioConfig::default(), &(original.terrain)());
    for (side, template) in earlier.sides.iter().zip(&rb_sim::pack::current().sides) {
        assert_eq!(side.name, template.name);
    }
}
