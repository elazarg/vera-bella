//! relay: order-trace drill, one order passed by voice (docs/01 §9.5). `relay2` shares its ground.
use crate::scenario::prelude::*;
use super::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "relay", order: 70, status: Status::Ready,
        title: "One order by voice", subtitle: "Leader sends a rifleman to a point",
        section: Section::Other, group: "Order relay", biome: None,
        summary: "Order trace drill: a leader in quiet open ground sends one rifleman 30 m away to a point 200 m off; no enemy",
        terrain: Arc::new(relay_terrain), build: Arc::new(relay), kind: Kind::Exercise, ends: None, attacker: US, objective: RELAY_POINT, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: Some(1),
    }
}

// ------------------------------------------------------------------ order-trace drills

/// Flat, open, quiet ground 400 × 400 m (ambient 40 dB): nothing between the men.
pub fn relay_terrain() -> Terrain { Terrain::flat(400.0, 400.0, 4.0) }

/// Where the rifleman is sent: 200 m north of his start.
pub const RELAY_POINT: V2 = V2 { x: 230.0, y: 300.0 };
/// The leader's start; the rifleman starts 30 m east of him.
pub const RELAY_LEADER: V2 = V2 { x: 200.0, y: 100.0 };

/// Order-trace drill (docs/01 §9.5, life of an order). One US section: the leader (a
/// platoon-echelon leader) and one rifleman 30 m east of him, who forms a one-man team under
/// him. Orders in this model address units, so "send the rifleman" is an order to the team.
/// The leader holds a move order for the team to `RELAY_POINT`, 200 m north of the rifleman,
/// and must pass it on by voice. No enemy. Everything that happens follows from one shouted
/// order: when it is received, adopted, acknowledged and acted on is fixed in advance by the
/// test `relay_order_trace` (crates/sim/tests/relay.rs).
pub fn relay(cfg: &ScenarioConfig, terrain: &Terrain) -> World { relay_world(cfg, terrain, 1) }

pub fn relay_world(cfg: &ScenarioConfig, terrain: &Terrain, riflemen: usize) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let sec;
    {
        let mut b = Builder::new(&mut w);
        let q = cfg.quality(US);
        let sig = if cfg.no_whistles { SignalPlan::default() } else { pack::current().signals(US) };
        sec = b.unit("Section", US, Echelon::Platoon, None, sig.clone(), q);
        b.person(sec, Billet::PlatoonLeader, "M1 carbine", 45, 2, RELAY_LEADER, std::f64::consts::FRAC_PI_2, q);
        for k in 0..riflemen {
            let team = b.unit(&format!("Team {}", k + 1), US, Echelon::Squad, Some(sec), sig.clone(), q);
            let off = if k == 0 { V2::new(30.0, 0.0) } else { V2::new(21.2, 21.2) };
            b.person(team, Billet::Rifleman, "M1 rifle", 88, 2, RELAY_LEADER + off, std::f64::consts::FRAC_PI_2, q);
        }
    }
    // The leader's order: take the team(s) to the point. With two teams the leader's plan
    // spreads them 40 m apart across the direction of march (doctrine `PassOn`).
    give_order(&mut w, sec, Task::Move { to: RELAY_POINT, formation: Formation::Wedge, pace: Pace::Walk }, true);
    w
}
