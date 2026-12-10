//! Vehicles as obstacles to men on foot (docs/18 §9, kernel `hulls`): a man ordered to walk
//! through a halted tank goes round it, never inside its hull, and gets where he was sent; a man
//! sent to the tank itself stops at its side; a towed gun's own detachment are not held off it.
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::{Billet, Echelon};
use rb_core::person::Pace;
use rb_core::platform::{Platform, PlatformId};
use rb_core::terrain::Terrain;
use rb_core::geom::point_segment;
use rb_core::{Side, V2};
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;

/// Sent once to a point at a walk.
struct Go(V2, bool);
impl Controller for Go {
    fn kind(&self) -> &'static str { "go" }
    fn reason(&self) -> &str { "goes" }
    fn step(&mut self, _obs: &Observation) -> Vec<Act> {
        if self.1 { return vec![] }
        self.1 = true;
        vec![Act::Move { to: self.0, pace: Pace::Walk }]
    }
}

/// A halted Sherman (a range target: no crew, never knocked out) at (100, 100) heading `heading`
/// and a man at `from` sent to `to`, for `secs`. Returns (closest the man came to the hull's
/// axis less its half-width, m; where he ended; whether he still has a destination; the hull's
/// half-width).
fn walk(heading: f64, from: V2, to: V2, secs: f64) -> (f64, V2, bool, f64) {
    let mut w = empty_world(1, Terrain::flat(200.0, 200.0, 4.0), rb_sim::pack::catalogue());
    let tyid = w.catalogue.find_platform("M4A3(75)W").expect("Sherman in the 1944 pack");
    let ty = w.catalogue.platform(tyid).clone();
    let mut pl = Platform::new(PlatformId(0), tyid, &ty, "Sherman".into(), Side(0), V2::new(100.0, 100.0), heading);
    pl.target = true;
    w.platforms.push(pl);
    let man = {
        let mut b = Builder::new(&mut w);
        let u = b.unit("Rifleman", Side(0), Echelon::Squad, None, Default::default(), Quality::TRAINED);
        b.person(u, Billet::Rifleman, "M1 rifle", 88, 0, from, (to - from).angle(), Quality::TRAINED)
    };
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    sim.seat(man, Box::new(Go(to, false)));
    let ax = V2::from_angle(heading) * (0.5 * (ty.hull.length_m - ty.hull.width_m));
    let (a, b) = (V2::new(100.0, 100.0) - ax, V2::new(100.0, 100.0) + ax);
    let half_w = 0.5 * ty.hull.width_m;
    let mut closest = f64::INFINITY;
    while sim.w.t < secs {
        sim.step();
        closest = closest.min(point_segment(sim.w.persons[man.0 as usize].pos, a, b).0 - half_w);
    }
    let p = &sim.w.persons[man.0 as usize];
    (closest, p.pos, p.move_to.is_some(), half_w)
}

#[test]
fn a_man_sent_through_a_halted_tank_goes_round_it() {
    // Broadside on: the tank heads east, the man walks north across its middle (slightly off
    // centre, so the shorter way is round its front).
    let (closest, end, moving, _) = walk(0.0, V2::new(100.3, 85.0), V2::new(100.3, 115.0), 40.0);
    assert!(closest > 0.0, "inside the hull: {closest:.2} m");
    assert!(closest < 1.0, "kept far off it: {closest:.2} m");
    assert!(!moving && end.dist(V2::new(100.3, 115.0)) < 0.5, "did not get there: at {end:?}");
    // End on: walking along the tank's axis from behind it to in front of it.
    let (closest, end, moving, _) = walk(0.0, V2::new(80.0, 100.0), V2::new(120.0, 100.0), 50.0);
    assert!(closest > 0.0, "inside the hull end on: {closest:.2} m");
    assert!(!moving && end.dist(V2::new(120.0, 100.0)) < 0.5, "did not get there end on: at {end:?}");
}

#[test]
fn a_man_sent_to_the_tank_itself_stops_at_its_side() {
    let (closest, end, moving, half_w) = walk(0.0, V2::new(100.0, 80.0), V2::new(100.0, 100.0), 30.0);
    assert!(closest > 0.0, "inside the hull: {closest:.2} m");
    assert!(!moving, "never arrived: at {end:?}");
    assert!((end.y - (100.0 - half_w)).abs() < 1.0, "not at its side: at {end:?}");
}
