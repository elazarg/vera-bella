//! A training roster. Only company totals, platoon types and the ambulance
//! count are sourced. The division into shifts and crews is an assumption.
use super::{Crew, Role, CLEAR, HQ};
use crate::scenario::{Builder, Quality};
use rb_core::{
    org::{Billet, Echelon},
    Side, UnitId, V2,
};

pub(super) fn site(i: usize) -> V2 {
    let (x, y) = [
        (400., 550.),
        (850., 400.),
        (1400., 500.),
        (1120., 1300.),
        (850., 1000.),
    ][i];
    V2::new(x, y)
}

struct Roster<'a, 'b> {
    builder: &'a mut Builder<'b>,
    crews: Vec<Crew>,
}

impl Roster<'_, '_> {
    fn unit(&mut self, name: &str, level: Echelon, parent: Option<UnitId>) -> UnitId {
        self.builder.unit(
            name,
            Side(0),
            level,
            parent,
            Default::default(),
            Quality::TRAINED,
        )
    }

    fn crew(&mut self, unit: UnitId, home: usize, role: Role, size: usize) {
        let mut members = Vec::with_capacity(size);
        for index in 0..size {
            let (label, billet) = match (role, index) {
                (Role::Watch, 0) => ("Officer", Billet::PlatoonLeader),
                (Role::Watch, 1) => ("Operator", Billet::Messenger),
                (Role::Watch, _) => ("Clerk", Billet::Guide),
                (Role::Runner, _) => ("Courier", Billet::Messenger),
                (Role::Truck | Role::Ambulance, 0) => ("Driver", Billet::Driver),
                (Role::Truck, _) => ("Stores", Billet::Guide),
                (Role::Bearer, _) => ("Bearer", Billet::Medic),
                _ => ("Attendant", Billet::Medic),
            };
            let id = self.builder.person_with_kit(
                unit,
                billet,
                Default::default(),
                site(home),
                0.,
                Quality::TRAINED,
            );
            self.builder.w.person_mut(id).name = format!("{label} {}", id.0);
            members.push(id);
        }
        self.crews.push(Crew {
            home,
            office: home,
            enabled: true,
            role,
            members,
            active: None,
        });
    }
}

pub(super) fn build(builder: &mut Builder<'_>) -> Vec<Crew> {
    let mut r = Roster {
        builder,
        crews: vec![],
    };
    let bn = r.unit("Medical battalion", Echelon::Battalion, None);
    // Two watches of six and five supply crews of six.
    for _ in 0..2 {
        r.crew(bn, HQ, Role::Watch, 6);
    }
    for _ in 0..5 {
        r.crew(bn, HQ, Role::Truck, 6);
    }
    for (home, name) in ["Collecting A", "Collecting B", "Collecting C", "Clearing"]
        .into_iter()
        .enumerate()
    {
        let company = r.unit(name, Echelon::Company, Some(bn));
        for _ in 0..2 {
            r.crew(
                company,
                home,
                Role::Watch,
                if home == CLEAR { 5 } else { 3 },
            );
            r.crew(company, home, Role::Runner, 1);
        }
        let platoons = if home == CLEAR {
            [
                ("Clearing I", Role::Clear, 10, 5),
                ("Clearing II", Role::Clear, 10, 5),
            ]
            .as_slice()
        } else {
            [
                ("Bearers", Role::Bearer, 10, 5),
                ("Station", Role::Intake, 6, 4),
                ("Ambulances", Role::Ambulance, 10, 2),
            ]
            .as_slice()
        };
        for &(label, role, count, size) in platoons {
            let platoon = r.unit(
                &format!("{name} · {label}"),
                Echelon::Platoon,
                Some(company),
            );
            for _ in 0..count {
                r.crew(platoon, home, role, size);
            }
        }
    }
    r.crews
}
