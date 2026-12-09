//! Regional wound model: AIS-style severity from region, mechanism and energy; bleeding,
//! haemorrhagic shock, death; buddy aid with pressure dressings.
//!
//! All tables in this file are grade D estimates shaped after the general picture in the
//! wound-ballistics and AIS literature (head and neck rifle wounds mostly critical or
//! unsurvivable, torso wounds serious to critical, limb wounds mostly moderate). They are
//! not taken from a specific table and must be replaced when a source is entered.
use rb_core::body::{Consciousness, Mechanism, Region, Wound};
use rb_core::events::Event;
use rb_core::ports::{BodyModel, Hit};
use rb_core::rng::tag;
use rb_core::{PersonId, Rng, World};

use crate::params as P;

/// Region classes used by the tables.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class { Head = 0, Neck, Thorax, Abdomen, Pelvis, Arm, Leg }
fn class(r: Region) -> Class {
    match r {
        Region::Head => Class::Head, Region::Neck => Class::Neck, Region::Thorax => Class::Thorax,
        Region::Abdomen => Class::Abdomen, Region::Pelvis => Class::Pelvis,
        Region::ArmL | Region::ArmR => Class::Arm, Region::LegL | Region::LegR => Class::Leg,
    }
}

/// P(AIS = 1..6) for a full-power rifle bullet (~3 kJ). Grade D estimate.
///
/// Head row (grade C/D, revised): "head" here is the whole head including the face and scalp,
/// as in Reister's tables, where face wounds are as common as head wounds among the wounded
/// (Reister 1973 T45: head 7.4 %, face 7.6 % of non-fatal wounds). Only a perforating brain
/// or brainstem wound is unsurvivable; facial, scalp, tangential and helmet-deflected hits are
/// mostly AIS 2-4. Target: about 0.45-0.5 of rifle head hits dead within the engagement,
/// derived from Reister's regional shares (head ~40 % of KIA vs ~15 % of WIA at ~0.22 KIA
/// per hit gives a pre-aid-station case fatality of ~0.45 for head hits, all agents; rifle
/// bullets somewhat above). The previous row (0.80 AIS 5-6) gave ~0.70 dead per head hit.
///
/// Head and neck rows revised 2026-12-09 (docs/17 §3; grade D, tuned T on the regional
/// fatality *derived* from Reister 1973 T38 + T45, grade C): measured over the 1944 roster a
/// single bullet killed 0.53 of the men it struck in the head and 0.62 in the neck (targets
/// 0.46 and 0.48), and head and neck made 0.68 of the single-bullet dead (Reister T45 KIA:
/// head, face and neck ~0.49 of the KIA with a known region). AIS 6 0.40 -> 0.36 and AIS 5
/// 0.12 -> 0.11 on the head; neck AIS 5-6 0.25/0.25 -> 0.20/0.20.
const AIS_BULLET: [[f64; 6]; 7] = [
    [0.05, 0.13, 0.20, 0.15, 0.11, 0.36], // head (incl. face, scalp)
    [0.00, 0.12, 0.25, 0.23, 0.20, 0.20], // neck
    [0.00, 0.05, 0.30, 0.35, 0.25, 0.05], // thorax
    [0.00, 0.05, 0.35, 0.35, 0.22, 0.03], // abdomen
    [0.00, 0.15, 0.40, 0.30, 0.15, 0.00], // pelvis
    [0.10, 0.55, 0.33, 0.02, 0.00, 0.00], // arm
    [0.05, 0.45, 0.40, 0.10, 0.00, 0.00], // leg (femur, femoral vessels: AIS 3-4)
];
/// P(AIS = 1..6) for a grenade fragment (~150 J). Grade D estimate.
///
/// Revised 2026-12-09 (docs/17 §3; grade D, tuned T on Beebe & DeBakey 1952 T67-T68, grade C:
/// grenade fragments 5 KIA per 100 men hit, artillery 15, mortar 9). The old rows killed 0.15
/// of the men struck by one fragment (0.06 even at under 150 J) and 0.38-0.40 of all the men
/// with fragment wounds only. A small fragment mostly makes a skin and muscle wound (AIS 1-2)
/// and only now and then reaches a vessel, the lung or the brain: weight moved to AIS 1-2,
/// most of it from AIS 4-6; AIS 3, which with the several wounds of a near burst still puts a
/// man down (INCAP), was cut least. The thorax keeps more of its AIS 4-5 (a fragment through
/// the chest wall makes a haemopneumothorax): with the thorax row cut like the others the
/// thorax share of the surviving wounded rose above Reister's band (0.13).
const AIS_FRAG: [[f64; 6]; 7] = [
    [0.25, 0.35, 0.20, 0.10, 0.07, 0.03],
    [0.25, 0.35, 0.25, 0.08, 0.05, 0.02],
    [0.20, 0.40, 0.24, 0.12, 0.04, 0.00],
    [0.25, 0.40, 0.25, 0.08, 0.02, 0.00],
    [0.35, 0.40, 0.20, 0.05, 0.00, 0.00],
    [0.60, 0.35, 0.05, 0.00, 0.00, 0.00],
    [0.50, 0.40, 0.09, 0.01, 0.00, 0.00],
];
/// Bleeding band (ml/s, sampled log-uniformly) by class and AIS 1..6. Grade D estimate.
///
/// Torso and neck AIS 4 (revised, grade D): AIS 4 ("severe") must stay clearly less lethal
/// than AIS 5 ("critical"); the AIS mortality ladder rises steeply from 4 to 5 (Baker et al.,
/// J Trauma 1974, ISS paper). Bleeding fast enough to reach class IV loss in 2-7 min is
/// named-vessel bleeding and belongs to AIS 5. Lung parenchyma bleeds at low (pulmonary)
/// pressure and is mostly self-limiting: most penetrating chest wounds need only a chest tube,
/// and "massive" haemothorax is >1500 ml (ATLS). Liver/spleen/mesenteric AIS 4 injuries kill
/// over tens of minutes to hours, not minutes (WWII abdominal wounded often reached surgery
/// alive hours later). So AIS 4 torso/neck bands are set to reach ~55 % loss in roughly
/// 8-25 min instead of 3-9 min. The old bands (thorax 5-15, abdomen 3-12, pelvis 5-15,
/// neck 5-20 ml/s) killed ~62 % of single AIS 4 torso hits within a median 8 min.
const BLEED: [[(f64, f64); 6]; 7] = [
    [(0.02, 0.2), (0.2, 1.0), (0.5, 2.0), (1.0, 3.0), (2.0, 5.0), (5.0, 20.0)],
    [(0.02, 0.2), (0.3, 1.0), (1.0, 5.0), (2.0, 8.0), (15.0, 40.0), (30.0, 80.0)],
    [(0.02, 0.2), (0.3, 1.0), (1.0, 5.0), (2.0, 6.0), (15.0, 30.0), (30.0, 80.0)],
    [(0.02, 0.2), (0.3, 1.0), (1.0, 4.0), (1.5, 6.0), (10.0, 25.0), (25.0, 60.0)],
    [(0.02, 0.2), (0.3, 1.0), (2.0, 6.0), (2.0, 8.0), (10.0, 30.0), (30.0, 60.0)],
    [(0.02, 0.2), (0.2, 1.0), (1.0, 5.0), (5.0, 15.0), (10.0, 20.0), (10.0, 20.0)],
    [(0.02, 0.2), (0.2, 1.0), (1.0, 5.0), (5.0, 15.0), (10.0, 25.0), (10.0, 25.0)],
];
/// Probability of immediate incapacitation by class and AIS 1..6. Grade D estimate, in the
/// spirit of Kokinakis-Sperrazza style criteria (CNS and massive thorax: immediate).
const INCAP: [[f64; 6]; 7] = [
    [0.10, 0.30, 0.70, 1.00, 1.00, 1.00],
    [0.05, 0.30, 0.30, 0.80, 0.90, 1.00],
    [0.05, 0.15, 0.40, 0.70, 0.90, 1.00],
    [0.03, 0.10, 0.30, 0.50, 0.80, 1.00],
    [0.03, 0.15, 0.50, 0.60, 0.80, 1.00],
    [0.00, 0.03, 0.10, 0.20, 0.30, 0.30],
    [0.00, 0.05, 0.15, 0.30, 0.40, 0.40],
];

fn sample_ais(table: &[f64; 6], rng: &mut Rng) -> u8 {
    let mut x = rng.f64() * table.iter().sum::<f64>();
    for (i, &p) in table.iter().enumerate() {
        if x < p { return i as u8 + 1 }
        x -= p;
    }
    6
}

/// Bleeding rate as a fraction of a wound's rate at normal pressure, for a blood loss fraction
/// `loss`: 1 while the loss is compensated (up to `LOSS_MOBILITY_ONSET`, ATLS class I-II, blood
/// pressure held), then falling linearly with the arterial pressure to `BLEED_FLOW_AT_DEATH` at
/// `LOSS_DEATH` (class IV). Flow through an open vessel goes with the pressure across it, and
/// the pressure falls once compensation fails (ATLS classes; Guyton's physiology; grade C for
/// the shape, D for the numbers). Before 2026-12-09 a wound bled at its full rate to the end,
/// so a torso wound of 2-6 ml/s that no dressing can stop killed every man it struck within
/// 8-25 min (docs/17 §3).
fn perfusion(loss: f64) -> f64 {
    let (on, end) = (P::LOSS_MOBILITY_ONSET.v(), P::LOSS_DEATH.v());
    if loss <= on { return 1.0 }
    let f = ((loss - on) / (end - on).max(1e-9)).clamp(0.0, 1.0);
    1.0 - (1.0 - P::BLEED_FLOW_AT_DEATH.v()) * f
}

/// Haemostasis a pressure dressing can reach on a region.
fn treat_target(r: Region) -> f64 {
    match class(r) {
        Class::Arm | Class::Leg => P::TREAT_LIMB.v(),
        Class::Head => P::TREAT_HEAD.v(),
        Class::Neck => P::TREAT_NECK.v(),
        _ => P::TREAT_TORSO.v(),
    }
}

/// The first body model. See the module documentation.
#[derive(Clone, Debug, Default)]
pub struct RegionalBody;

impl RegionalBody {
    pub fn new() -> Self { RegionalBody }

    /// Severity of a hit (exposed for analysis and tests).
    pub fn severity(&self, region: Region, mechanism: Mechanism, energy_j: f64, rng: &mut Rng) -> u8 {
        let c = class(region) as usize;
        let (table, eref) = match mechanism {
            Mechanism::Bullet => (&AIS_BULLET[c], P::BULLET_E_REF.v()),
            _ => (&AIS_FRAG[c], P::FRAG_E_REF.v()),
        };
        let mut ais = sample_ais(table, rng);
        let e = energy_j.max(0.0);
        if e < eref {
            if ais > 1 && rng.chance((1.0 - e / eref).clamp(0.0, 0.8)) { ais -= 1 }
        } else if ais < 6 && rng.chance(((e - eref) / (3.0 * eref)).clamp(0.0, 0.4)) {
            ais += 1
        }
        ais
    }
}

impl BodyModel for RegionalBody {
    fn apply_hit(&self, w: &mut World, hit: &Hit, rng: &mut Rng) {
        let t = w.t;
        let Some(p) = w.persons.get_mut(hit.victim.0 as usize) else { return };
        if p.body.dead { return }
        let ais = self.severity(hit.region, hit.mechanism, hit.energy_j, rng);
        let c = class(hit.region);
        let (mut lo, mut hi) = BLEED[c as usize][ais as usize - 1];
        if ais == 3 && matches!(c, Class::Arm | Class::Leg) && rng.chance(P::MAJOR_VESSEL_P.v()) { lo = 5.0; hi = 15.0; }
        let bleed = lo * (hi / lo).powf(rng.f64());
        p.body.wounds.push(Wound { region: hit.region, mechanism: hit.mechanism, ais, bleed_ml_s: bleed, haemostasis: 0.0, inflicted_at: t, energy_j: hit.energy_j, dressed: false });
        let mut events = vec![Event::Wounded { t, who: p.id, region: hit.region, ais }];

        if ais >= 6 {
            let b = &mut p.body;
            b.dead = true;
            b.died_at = Some(t);
            b.consciousness = Consciousness::Unconscious;
            b.capacities.mobility = 0.0; b.capacities.arm_left = 0.0; b.capacities.arm_right = 0.0;
            events.push(Event::Died { t, who: p.id });
            w.log.events.extend(events);
            return;
        }

        let was_down = p.is_casualty();
        // Functional capacity loss.
        let caps = &mut p.body.capacities;
        let a = ais as usize - 1;
        match hit.region {
            Region::LegL | Region::LegR => caps.mobility *= [0.9, 0.5, 0.2, 0.05, 0.0][a.min(4)],
            Region::ArmL => caps.arm_left *= [0.8, 0.4, 0.1, 0.0, 0.0][a.min(4)],
            Region::ArmR => caps.arm_right *= [0.8, 0.4, 0.1, 0.0, 0.0][a.min(4)],
            Region::Pelvis => caps.mobility *= if ais >= 3 { 0.3 } else { 0.7 },
            Region::Thorax | Region::Abdomen => {
                caps.mobility *= (1.0 - 0.15 * ais as f64).max(0.1);
                caps.arm_left *= (1.0 - 0.1 * ais as f64).max(0.2);
                caps.arm_right *= (1.0 - 0.1 * ais as f64).max(0.2);
            }
            Region::Head => if ais >= 3 { caps.vision *= 0.5; caps.hearing *= 0.7 },
            Region::Neck => if ais >= 3 { caps.arm_left *= 0.7; caps.arm_right *= 0.7 },
        }

        // Immediate incapacitation.
        if rng.chance(INCAP[c as usize][a]) {
            let b = &mut p.body;
            if matches!(c, Class::Head | Class::Neck) || (matches!(c, Class::Thorax | Class::Abdomen | Class::Pelvis) && ais >= 4) {
                b.consciousness = Consciousness::Unconscious;
            } else if b.consciousness == Consciousness::Alert {
                b.consciousness = Consciousness::Impaired;
            }
            b.capacities.mobility = b.capacities.mobility.min(0.2);
            b.capacities.arm_left = b.capacities.arm_left.min(0.3);
            b.capacities.arm_right = b.capacities.arm_right.min(0.3);
            if !was_down { events.push(Event::Incapacitated { t, who: p.id }) }
        }
        w.log.events.extend(events);
    }

    fn physiology(&self, w: &mut World, dt: f64) {
        let t = w.t;
        let (seed, tick) = (w.seed, w.tick);
        for p in w.persons.iter_mut() {
            let b = &mut p.body;
            if b.dead { continue }
            // Fatigue recovery at rest, hearing recovery.
            if p.vel.len() < P::REST_SPEED.v() { p.physio.fatigue *= (-dt / P::FATIGUE_REST_TAU.v()).exp() }
            b.hearing_shift_db *= (-dt / P::HEARING_TAU.v()).exp();
            if b.wounds.is_empty() { continue }

            // Bleeding and spontaneous clotting of small wounds. Flow from a wound follows the
            // pressure driving it (`perfusion`): full while the loss is compensated, falling as
            // the pressure falls in class III-IV shock.
            let mut ais5 = 0;
            let pf = perfusion(b.blood_loss_fraction());
            for wd in b.wounds.iter_mut() {
                let tau = match wd.ais { 1 => P::CLOT_TAU_AIS1.v(), 2 => P::CLOT_TAU_AIS2.v(), 3 => P::CLOT_TAU_AIS3.v(), _ => f64::INFINITY };
                let rate = wd.bleed_ml_s * (1.0 - wd.haemostasis) * pf;
                b.blood_ml -= rate * dt;
                // Clotting closes the remaining open fraction: (1 - haemostasis) decays with tau.
                if tau.is_finite() { wd.haemostasis = 1.0 - (1.0 - wd.haemostasis) * (-dt / tau).exp() }
                if wd.ais == 5 { ais5 += 1 }
            }
            b.blood_ml = b.blood_ml.max(0.0);
            let loss = b.blood_loss_fraction();

            // Mobility (and arm use) capped by blood loss.
            let onset = P::LOSS_MOBILITY_ONSET.v();
            let cap = if loss <= onset { 1.0 }
                else if loss <= P::LOSS_UNCONSCIOUS.v() { 1.0 - 0.8 * (loss - onset) / (P::LOSS_UNCONSCIOUS.v() - onset) }
                else { (0.2 * (P::LOSS_DEATH.v() - loss) / (P::LOSS_DEATH.v() - P::LOSS_UNCONSCIOUS.v())).max(0.0) };
            b.capacities.mobility = b.capacities.mobility.min(cap);
            b.capacities.arm_left = b.capacities.arm_left.min(cap.max(0.0));
            b.capacities.arm_right = b.capacities.arm_right.min(cap.max(0.0));

            let mut died = loss >= P::LOSS_DEATH.v();
            if !died && ais5 > 0 {
                let mut rng = Rng::stream(seed, &[tag::WOUNDS, 1, p.id.0 as u64, tick]);
                died = rng.hazard(P::AIS5_DEATH_RATE.v() * ais5 as f64, dt);
            }
            if died {
                b.dead = true;
                b.died_at = Some(t);
                b.consciousness = Consciousness::Unconscious;
                w.log.events.push(Event::Died { t, who: p.id });
                continue;
            }
            if loss >= P::LOSS_UNCONSCIOUS.v() {
                if b.consciousness != Consciousness::Unconscious {
                    b.consciousness = Consciousness::Unconscious;
                    w.log.events.push(Event::Incapacitated { t, who: p.id });
                }
            } else if loss >= P::LOSS_IMPAIRED.v() && b.consciousness == Consciousness::Alert {
                b.consciousness = Consciousness::Impaired;
            }
        }
    }

    fn treat(&self, w: &mut World, medic: PersonId, patient: PersonId, dt: f64) {
        let (mi, pi) = (medic.0 as usize, patient.0 as usize);
        if mi >= w.persons.len() || pi >= w.persons.len() || dt <= 0.0 { return }
        let (handling, speedup) = {
            let m = &w.persons[mi];
            if !m.can_act() || m.pos.dist(w.persons[pi].pos) > P::TREAT_REACH.v() { return }
            (m.body.capacities.weapon_handling().max(0.2), if m.billet.traits().medic { P::TREAT_MEDIC_SPEEDUP.v() } else { 1.0 })
        };
        if w.persons[pi].body.dead { return }
        // Work on the wound bleeding most that is not yet as controlled as it can be.
        let Some(wi) = w.persons[pi].body.wounds.iter().enumerate()
            .filter(|(_, wd)| wd.haemostasis < 0.98 * treat_target(wd.region) && wd.bleed_ml_s > 0.0)
            .max_by(|a, b| (a.1.bleed_ml_s * (1.0 - a.1.haemostasis)).total_cmp(&(b.1.bleed_ml_s * (1.0 - b.1.haemostasis))))
            .map(|(i, _)| i) else { return };
        // An undressed wound needs a dressing: helper's kit first.
        if !w.persons[pi].body.wounds[wi].dressed {
            if mi != pi && w.persons[mi].kit.first_aid_dressings > 0 {
                w.persons[mi].kit.first_aid_dressings -= 1;
            } else if w.persons[pi].kit.first_aid_dressings > 0 {
                w.persons[pi].kit.first_aid_dressings -= 1;
            } else {
                return; // bare-hand pressure only lasts while held; not modelled
            }
        }
        let tau = P::TREAT_TAU.v() / (speedup * handling);
        let wd = &mut w.persons[pi].body.wounds[wi];
        wd.dressed = true;
        let target = treat_target(wd.region);
        wd.haemostasis += (target - wd.haemostasis) * (1.0 - (-dt / tau).exp());
    }
}
