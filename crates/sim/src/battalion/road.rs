//! A local ordinary Sim owns the borrowed ambulance from departure to
//! return. The shift still owns dispatch, patient custody and signatures.
//! Nothing here reads a future shift, an interpolated path or a due time.
use super::{site, Run, BORROWER, CLEAR, LENDER, STEP};
use crate::{default_models, scenario::empty_world, Sim};
use rb_core::{
    control::{Act, Controller, Observation},
    data::{Grade, Param},
    org::{Echelon, Formation, Unit},
    platform::{
        Aboard, HullBox, Mobility, Part, Platform, PlatformClass, PlatformId, PlatformType,
        PlatformTypeId, SlotRole, SlotType,
    },
    PersonId, UnitId, V2, V3,
};

/// Single assumed speed for all legs, including the empty return.
pub const SPEED: f64 = 2.0;

#[derive(Debug)]
pub struct Leg {
    pub duty: usize,
    pub start: u32,
    pub to: usize,
    /// Physical stop on the ordinary engine clock, before the next desk tick.
    pub stopped: Option<f64>,
}

#[derive(Debug)]
pub struct Journey {
    pub crew: usize,
    pub sites: [V2; super::COMPANIES],
    pub legs: Vec<Leg>,
    pub positions: Vec<(u32, V2)>,
}

struct Driver(Option<V2>);

impl Controller for Driver {
    fn kind(&self) -> &'static str {
        "Ambulance crew"
    }
    fn step(&mut self, _: &Observation) -> Vec<Act> {
        self.0
            .take()
            .map(|to| Act::Drive {
                to: Some(to),
                speed: SPEED,
            })
            .into_iter()
            .collect()
    }
}

// Exercise geometry and kinematics. Cases travel as a manifest, not as additional staff.
pub(super) fn ambulance() -> PlatformType {
    let p = |v, unit| Param::new(v, unit, Grade::D, "Unarmed service exercise, assumed");
    let seat = |role, y| SlotType {
        role,
        part: Part::Hull,
        seat: V3::new(0., y, 1.),
        eye: V3::new(0., y, 1.5),
        hatch: false,
        eye_open_z: 1.5,
        ports: vec![],
        exit_s: p(2., "s"),
    };
    PlatformType {
        name: "Exercise ambulance",
        class: PlatformClass::Truck,
        hull: HullBox {
            length_m: 5.,
            width_m: 2.,
            height_m: 2.3,
            clearance_m: 0.3,
        },
        slots: vec![
            seat(SlotRole::Driver, 0.45),
            seat(SlotRole::Passenger, -0.45),
        ],
        mobility: Mobility {
            road_mps: p(SPEED, "m/s"),
            cross_mps: p(SPEED, "m/s"),
            reverse_mps: p(1., "m/s"),
            turn_rad_s: p(0.5, "rad/s"),
            turret_rad_s: p(0., "rad/s"),
            max_slope: p(0.3, "rad"),
            accel_mps2: p(1., "m/s²"),
            mass_t: p(3., "t"),
            breach: vec![],
            moving_db: p(75., "dB"),
            idle_db: p(60., "dB"),
            fell_m: p(0., "m"),
            push_wall_m2: 0.,
            fuel: None,
            trench_m: None,
            step_m: None,
            mtbf_km: None,
            wire_lane_m: None,
            track_gauge_m: None,
        },
        placeholder: true,
        turret: None,
        plates: vec![],
        components: vec![],
        mounts: vec![],
        gun: None,
        night: None,
        gunnery: Default::default(),
        ammo_fire: Default::default(),
    }
}

pub(super) struct Vehicle {
    sim: Sim,
    pub log: Journey,
    pub returned: bool,
}

impl Vehicle {
    pub fn new(r: &Run, crew: usize, at: u32) -> Self {
        let w = &r.world;
        let members = &r.crews[crew].members;
        assert_eq!(members.len(), 2);
        let mut local = empty_world(w.seed, w.terrain.clone(), w.catalogue.clone());
        local.tick = (at as f64 / local.dt).round() as u64;
        local.t = at as f64;
        let ty = ambulance();
        let pos = site(LENDER);
        let mut van = Platform::new(
            PlatformId(0),
            PlatformTypeId(local.catalogue.platforms.len() as u16),
            &ty,
            ty.name.into(),
            w.person(members[0]).side,
            pos,
            (site(BORROWER) - pos).angle(),
        );
        local.catalogue.platforms.push(ty);
        van.unit = Some(UnitId(0));
        let mut unit = Unit {
            id: UnitId(0),
            name: format!("Ambulance {crew}"),
            echelon: Echelon::Team,
            parent: None,
            children: vec![],
            members: vec![],
            formation: Formation::File,
            ..w.unit(w.person(members[0]).unit).clone()
        };
        for (slot, &source) in members.iter().enumerate() {
            let mut person = w.person(source).clone();
            person.id = PersonId(slot as u32);
            person.unit = unit.id;
            unit.members.push(person.id);
            van.crew[slot] = Some(person.id);
            local.aboard.push(Some(Aboard {
                platform: van.id,
                slot: slot as u8,
            }));
            local.persons.push(person);
        }
        local.units.push(unit);
        local.platforms.push(van);
        let mut sim = Sim::new(
            local,
            default_models(),
            vec![Box::new(Driver(None)), Box::new(Driver(None))],
        );
        sim.policy.enabled = false;
        sim.rates.enabled = false;
        Self {
            sim,
            log: Journey {
                crew,
                sites: std::array::from_fn(site),
                legs: vec![],
                positions: vec![(at, pos)],
            },
            returned: false,
        }
    }

    // Dispatch and the turn are separate decisions. Clear provisional due
    // times before any shift interval can act on them.
    pub fn dispatch(&mut self, r: &mut Run, t: u32) {
        let Some(k) = r.crews[self.log.crew].active else {
            return;
        };
        let d = &mut r.duties[k];
        let to = if d.start == t {
            d.turn = None;
            d.end = None;
            d.transfer_to.unwrap_or(CLEAR)
        } else if d.turn == Some(t) {
            d.office
        } else {
            return;
        };
        self.log.legs.push(Leg {
            duty: k,
            start: t,
            to,
            stopped: None,
        });
        self.sim.seat(PersonId(0), Box::new(Driver(Some(site(to)))));
    }

    pub fn advance(&mut self, r: &mut Run, t: u32) {
        let c = self.log.crew;
        let leg = self
            .log
            .legs
            .last_mut()
            .expect("departed on first transfer");
        let target = site(leg.to);
        debug_assert!((self.sim.w.t - (t - STEP) as f64).abs() < 1e-6);
        while self.sim.w.t + 1e-6 < t as f64 {
            self.sim.step();
            let v = &self.sim.w.platforms[0];
            if leg.stopped.is_none()
                && v.move_to.is_none()
                && v.speed == 0.
                && v.pos.dist(target) <= 2.
            {
                leg.stopped = Some(self.sim.w.t);
            }
        }
        self.log.positions.push((t, self.sim.w.platforms[0].pos));
        for (person, &source) in self.sim.w.persons.iter().zip(&r.crews[c].members) {
            let p = r.world.person_mut(source);
            p.pos = person.pos;
            p.physio = person.physio.clone();
        }
        if leg.stopped.is_some_and(|at| at > (t - STEP) as f64) {
            assert_eq!(r.crews[c].active, Some(leg.duty));
            let d = &mut r.duties[leg.duty];
            if d.turn.is_none() {
                d.turn = Some(t);
                if d.transfer_to.is_none() {
                    return;
                }
                self.returned = d.transfer_to == Some(LENDER);
            }
            d.end = Some(t);
        }
    }
}
