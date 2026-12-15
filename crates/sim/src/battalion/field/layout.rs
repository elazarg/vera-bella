//! Exercise bays in metres. Each station has separate receiving places.
//! A manifest changes hands within a station, with no time for internal sorting.
use super::super::{road, Crew, Role, Run, CLEAR};
use crate::scenario::{Builder, Quality};
use rb_core::{
    org::{Billet, Echelon},
    platform::{Aboard, Platform, PlatformId, PlatformTypeId},
    Side, World, V2,
};

pub(super) const FORWARD: f64 = 500.;
pub(super) const RELAY: f64 = 920.;
pub(super) const REAR: f64 = 1600.;
pub(super) const PARK: f64 = 610.;
pub(super) const TRANSFER_Y: f64 = 585.;
pub(super) const LOAN_X: f64 = 765.;

pub(super) fn station(office: usize) -> V2 {
    match office {
        0..=2 => V2::new(740. + 50. * office as f64, 565.),
        CLEAR => V2::new(760., REAR + 20.),
        _ => V2::new(676., 490.),
    }
}

pub(super) fn offset(i: usize, n: usize) -> V2 {
    V2::new((i as f64 - (n - 1) as f64 / 2.) * 1.4, 0.)
}

#[derive(Debug)]
pub struct Place {
    pub start: V2,
    pub vehicle: Option<PlatformId>,
}

fn attach(run: &mut Run, relay: bool) {
    let mut b = Builder::new(&mut run.world);
    for office in 0..=CLEAR {
        let (name, role, count) = if office == CLEAR {
            ("Army ambulance platoon".to_owned(), Role::Shuttle, 10)
        } else {
            (format!("Field detachment {}", office + 1), Role::Aid, 6)
        };
        let unit = b.unit(
            &name,
            Side(0),
            Echelon::Platoon,
            None,
            Default::default(),
            Quality::TRAINED,
        );
        for _ in 0..count {
            let members = (0..2)
                .map(|k| {
                    let billet = if role == Role::Shuttle && k == 0 {
                        Billet::Driver
                    } else {
                        Billet::Medic
                    };
                    let id = b.person_with_kit(
                        unit,
                        billet,
                        Default::default(),
                        station(office),
                        0.,
                        Quality::TRAINED,
                    );
                    b.w.person_mut(id).name = format!("{} {}", name, id.0);
                    id
                })
                .collect();
            run.crews.push(Crew {
                home: office,
                office,
                role,
                members,
                active: None,
                enabled: role != Role::Shuttle || relay,
            });
        }
    }
}

fn park(w: &mut World, c: &Crew, pos: V2, ty: PlatformTypeId) -> PlatformId {
    let id = PlatformId(w.platforms.len() as u32);
    let spec = w.catalogue.platform(ty);
    let mut v = Platform::new(
        id,
        ty,
        spec,
        format!("{:?} {}", c.role, id.0),
        Side(0),
        pos,
        std::f64::consts::FRAC_PI_2,
    );
    v.unit = Some(w.person(c.members[0]).unit);
    assert_eq!(v.crew.len(), c.members.len());
    for (k, &p) in c.members.iter().enumerate() {
        w.aboard[p.0 as usize] = Some(Aboard {
            platform: id,
            slot: k as u8,
        });
        v.crew[k] = Some(p);
    }
    w.platforms.push(v);
    id
}

pub(super) fn install(r: &mut Run, relay: bool) -> Vec<Place> {
    attach(r, relay);
    let w = &mut r.world;
    w.aboard.resize(w.persons.len(), None);
    let ambulance = PlatformTypeId(w.catalogue.platforms.len() as u16);
    w.catalogue.platforms.push(road::ambulance());
    // Same assumed kinematics. Two in front, four stores staff in the back.
    let mut truck = road::ambulance();
    truck.name = "Stores truck";
    for i in 0..4 {
        let mut seat = truck.slots[1].clone();
        seat.seat.x = if i < 2 { -1. } else { -1.8 };
        if i % 2 == 0 {
            seat.seat.y = 0.45
        }
        truck.slots.push(seat);
    }
    let stores = PlatformTypeId(w.catalogue.platforms.len() as u16);
    w.catalogue.platforms.push(truck);
    let mut places = Vec::new();
    for (i, c) in r.crews.iter().enumerate() {
        let n = r.crews[..i]
            .iter()
            .filter(|x| x.home == c.home && x.role == c.role)
            .count() as f64;
        let base = station(c.home);
        let start = match c.role {
            Role::Aid => V2::new(base.x - 20. + 8. * n, 425.),
            Role::Bearer => V2::new(base.x - 18. + 4. * n, 550.),
            Role::Ambulance => V2::new(base.x - 20. + 4.5 * n, PARK),
            Role::Truck => V2::new(676. + 8. * n, 510. + 8. * n),
            // The attached platoon remains parked during direct service.
            // Its ten bays must leave the through lanes open in either exercise.
            Role::Shuttle => {
                let bays = [744., 749., 754., 759., 794., 799., 804., 809., 814., 844.];
                V2::new(bays[n as usize], RELAY + 15.)
            }
            Role::Watch => base + V2::new(0., 3. * n),
            Role::Runner => base + V2::new(8., 3. * n),
            Role::Intake => base + V2::new(-15. + 6. * n, 9.),
            Role::Clear => base + V2::new(-48. + 12. * (n % 9.), 9. + 4. * (n / 9.).floor()),
        };
        let vehicle = match c.role {
            Role::Ambulance | Role::Shuttle => Some(park(w, c, start, ambulance)),
            Role::Truck => Some(park(w, c, start, stores)),
            _ => None,
        };
        for (k, &id) in c.members.iter().enumerate() {
            let p = if let Some(v) = vehicle {
                let van = &w.platforms[v.0 as usize];
                let ty = w.catalogue.platform(van.ty);
                let s = &ty.slots[k];
                van.to_world(ty, s.part, s.seat).xy()
            } else {
                start + offset(k, c.members.len())
            };
            w.person_mut(id).pos = p;
        }
        places.push(Place { start, vehicle });
    }
    places
}
