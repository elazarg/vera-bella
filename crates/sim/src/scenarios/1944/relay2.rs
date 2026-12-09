//! relay2: the order-trace drill with two riflemen and two orders in turn.
use crate::scenario::prelude::*;
use super::relay::{relay_terrain, relay_world, RELAY_POINT};
use super::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "relay2", order: 80, status: Status::Ready,
        title: "Two orders in turn", subtitle: "One leader, two riflemen",
        section: Section::Other, group: "Order relay", biome: None,
        summary: "Order trace drill: one leader, two riflemen 30 m away, two orders in turn (one utterance at a time); no enemy",
        terrain: Arc::new(relay_terrain), build: Arc::new(relay2), kind: Kind::Exercise, ends: None, attacker: US, objective: RELAY_POINT, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: Some(1),
    }
}

/// Variant of [`relay`](super::relay::relay) with two riflemen, 30 m east and 30 m north-east of the leader, each a
/// one-man team, and an order for each: the leader can say only one at a time.
pub fn relay2(cfg: &ScenarioConfig, terrain: &Terrain) -> World { relay_world(cfg, terrain, 2) }
