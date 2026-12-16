//! Regional wound model: AIS-style severity from region, mechanism and energy; bleeding,
//! haemorrhagic shock, death; buddy aid with pressure dressings.
//!
//! All tables in this file are grade D estimates shaped after the general picture in the
//! wound-ballistics and AIS literature (head and neck rifle wounds mostly critical or
//! unsurvivable, torso wounds serious to critical, limb wounds mostly moderate). They are
//! not taken from a specific table and must be replaced when a source is entered.
use rb_core::body::{Consciousness, Gait, Mechanism, Region, Wound};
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
/// man down (INCAP), was cut least.
const AIS_FRAG: [[f64; 6]; 7] = [
    [0.25, 0.35, 0.20, 0.10, 0.07, 0.03],
    [0.25, 0.35, 0.25, 0.08, 0.05, 0.02],
    [0.30, 0.40, 0.20, 0.08, 0.02, 0.00],
    [0.25, 0.40, 0.25, 0.08, 0.02, 0.00],
    [0.35, 0.40, 0.20, 0.05, 0.00, 0.00],
    [0.60, 0.35, 0.05, 0.00, 0.00, 0.00],
    [0.50, 0.40, 0.09, 0.01, 0.00, 0.00],
];
/// P(AIS = 1..6) for a man struck by the projectile itself or a shaped-charge jet, by region
/// class (`Mechanism::Shot`; docs/65 §65.18.2). Grade D, from the agent and the AIS dictionary
/// (AAAM, AIS 1990/2005; memory): an armour-piercing shot of 2-20 kJ or a jet through the head,
/// neck or trunk crushes or transects what it meets (AIS 6, 5 where it passes the edge of the
/// abdomen or pelvis); through a limb it takes it off (traumatic amputation: arm AIS 3, leg above
/// the knee AIS 4, with the femoral vessels AIS 5). Before 2026-12-16 these men drew from the
/// grenade-fragment table (AIS_FRAG) and 1 in 90 died at once.
const AIS_SHOT: [[f64; 6]; 7] = [
    [0.00, 0.00, 0.00, 0.00, 0.05, 0.95],
    [0.00, 0.00, 0.00, 0.00, 0.10, 0.90],
    [0.00, 0.00, 0.00, 0.05, 0.20, 0.75],
    [0.00, 0.00, 0.00, 0.10, 0.40, 0.50],
    [0.00, 0.00, 0.05, 0.25, 0.40, 0.30],
    [0.00, 0.00, 0.40, 0.50, 0.10, 0.00],
    [0.00, 0.00, 0.10, 0.60, 0.30, 0.00],
];
/// Energy below which a shot or jet strikes with less than its full effect, J (a jet's
/// residual, a spent core): one AIS step less with chance up to 0.8 as for the other tables.
/// Grade D (a jet's residual through a hull is put at 2 kJ in rb-effects `armour`).
const SHOT_E_REF_J: f64 = 2000.0;
/// P(AIS = 1..6) for a man inside a vehicle when its ammunition explodes around him
/// (`Mechanism::Blast`), any region. Grade D. Such a man "dies or is terribly burned" (the rule's
/// own statement, docs/14 §7): a propellant and filler explosion in a closed compartment, the
/// turret lifted off, is not survived except by chance. Before 2026-12-16 three 3 kJ burns from
/// the grenade-fragment table killed 7 % at once (docs/65 §65.18.2).
const AIS_BLAST: [f64; 6] = [0.00, 0.00, 0.00, 0.05, 0.10, 0.85];
/// P(AIS = 1..6) of one burn in a burning vehicle (`Mechanism::Burn`), any region. AIS of a
/// burn is set by the body surface burnt (AIS dictionary, memory, unverified: 2nd-3rd degree
/// under 10 % TBSA 1, 10-19 % 2, 20-29 % 3, 30-39 % 4, 40-89 % 5, 90 % and over 6). Shape:
/// Israeli tank crews 1973, about a fifth of the burns minor (Shafir, Nili and Kedem, Isr J Med
/// Sci 20, 1984, pp. 311-313, abstract as indexed; grade C): AIS 1-2 0.21; the rest grade D.
/// A trapped man burns again and again (the kernel's hazard): the dead of a burning tank are
/// the men who could not get out (the same study, 1982: 47 % of the burnt tank crewmen burnt
/// to death, "all" with other injuries that kept them from escaping; C).
const AIS_BURN: [f64; 6] = [0.08, 0.13, 0.27, 0.24, 0.23, 0.05];
/// Immediate incapacitation by a burn, by AIS 1..6. Grade D: burns hurt but seldom stop a man
/// from climbing out (the 1982 finding above: those burnt to death were held by other wounds).
const INCAP_BURN: [f64; 6] = [0.00, 0.00, 0.05, 0.15, 0.30, 1.00];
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

/// What a wound leaves a man able to do on his legs, by class and AIS 1..5 (AIS 6 kills): the
/// fastest gait and his speed at it as a fraction of a sound man's (docs/17 §7). Several wounds:
/// the least gait, the product of the speeds. Grade C for the categories, D for the cells.
///
/// The AIS dictionary (AAAM, AIS 1990/2005) fixes what each cell holds: a leg AIS 2 is a
/// through-and-through muscle wound or a closed tibia or fibula fracture, AIS 3 a femoral shaft
/// or open tibial fracture or a major vessel (no weight on the leg), AIS 4 a mangled limb or
/// traumatic amputation; pelvis AIS 2 a buttock or stable ring wound, AIS 3 an unstable ring
/// fracture, AIS 4-5 an open or crushed pelvis; thorax AIS 3 a haemothorax or pneumothorax, AIS 4
/// a tension pneumothorax, flail chest or major lung laceration; abdomen AIS 3 a minor
/// liver/spleen/bowel injury, AIS 4 a major one. What a man can still do with each: FM 8-10 (1942,
/// Medical Service of Field Units) and FM 21-11 (1944, First Aid for Soldiers) sort the wounded
/// into walking wounded, who make their own way to the aid station, and litter cases (fractures
/// of the thigh and leg, chest, abdominal and severe head wounds), who are carried; a fractured
/// leg is splinted where the man lies and he is not to walk on it. Beebe & DeBakey (1952) and the
/// WWII aid-station accounts give the same sorting (abdominal wounded "should not walk"; chest
/// wounded may walk short distances, breathless). A man who cannot take weight on a leg can still
/// drag himself on his elbows (crawl); the crawl speed then is a fraction of the sound crawl.
/// Before 2026-12-10 the only limit was a speed factor (leg AIS 2 x0.5, thorax AIS 3 x0.55,
/// incapacitation x0.2, a man moving at all from 0.15): men down with a thorax AIS 3 walked at
/// 0.36 m/s for 15 min, leg AIS 3 men walked and leg AIS 2 men rushed at 1.6-2.0 m/s
/// (Lanzerath, Kommerscheidt gallery 938cc52).
const GAIT: [[(Gait, f64); 5]; 7] = [
    // head: concussion and dizziness from AIS 3, a conscious AIS 4 (depressed fracture) crawls
    [(Gait::Run, 1.0), (Gait::Run, 0.9), (Gait::Walk, 0.6), (Gait::Crawl, 0.4), (Gait::Immobile, 0.0)],
    // neck
    [(Gait::Run, 1.0), (Gait::Quick, 0.9), (Gait::Walk, 0.6), (Gait::Crawl, 0.4), (Gait::Immobile, 0.0)],
    // thorax: haemo/pneumothorax walks slowly, breathless; AIS 4 crawls at most
    [(Gait::Run, 1.0), (Gait::Quick, 0.8), (Gait::Walk, 0.5), (Gait::Crawl, 0.4), (Gait::Immobile, 0.0)],
    // abdomen: bent double; AIS 4 crawls at most
    [(Gait::Run, 1.0), (Gait::Quick, 0.8), (Gait::Walk, 0.4), (Gait::Crawl, 0.3), (Gait::Immobile, 0.0)],
    // pelvis: a buttock wound limps, a ring fracture takes no weight
    [(Gait::Run, 0.95), (Gait::Walk, 0.6), (Gait::Crawl, 0.5), (Gait::Crawl, 0.25), (Gait::Immobile, 0.0)],
    // arm: the legs are sound; a shattered arm will not let him run
    [(Gait::Run, 1.0), (Gait::Run, 1.0), (Gait::Quick, 0.9), (Gait::Walk, 0.8), (Gait::Walk, 0.6)],
    // leg: a limp, then no weight on it
    [(Gait::Run, 0.95), (Gait::Walk, 0.6), (Gait::Crawl, 0.5), (Gait::Crawl, 0.25), (Gait::Immobile, 0.0)],
];

/// The gait blood loss leaves (docs/17 §7): from class II (15 %, `LOSS_MOBILITY_ONSET`) a man
/// can walk but not run (tachycardia, faintness on exertion); from class III (30 %,
/// `LOSS_IMPAIRED`) he cannot stand without fainting (hypotension, confusion) and at most
/// crawls; class IV (40 %) is unconsciousness. ATLS haemorrhage classes; grade C for the classes,
/// D for the gaits.
fn loss_gait(loss: f64) -> Gait {
    if loss >= P::LOSS_IMPAIRED.v() { Gait::Crawl } else if loss >= P::LOSS_MOBILITY_ONSET.v() { Gait::Walk } else { Gait::Run }
}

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

/// What a wound that leaves a man on his feet does to his hands and aim: pain, shock and the
/// shaking of a hurt man, as a factor on both arms (`Capacities::weapon_handling`: reload time,
/// aim, throw), by region class and AIS 1..5 (docs/41 §4; `WOUND_WILL` switch, applied by rb-sim
/// kernel `wound_will` once per wound, on top of the arm and torso factors `inflict` already
/// sets and the blood-loss cap of `physiology`). Arm wounds: 1 (their own row already cuts the
/// arm). Grade D: the medical histories (Beebe and DeBakey 1952; the Surgeon General's Wound
/// Ballistics, 1962, ch. on the Bougainville survey) give incapacitation by region and time,
/// not rates of fire; the cells are estimates shaped on them: a head or neck wound dazes, a
/// torso wound hurts on every breath and every movement of the arms, a leg wound least (he
/// fires lying or kneeling).
const PAIN_HANDLING: [[f64; 5]; 7] = [
    [0.9, 0.7, 0.5, 0.4, 0.3],  // head
    [0.9, 0.7, 0.5, 0.4, 0.3],  // neck
    [0.9, 0.8, 0.6, 0.5, 0.4],  // thorax
    [0.9, 0.8, 0.6, 0.5, 0.4],  // abdomen
    [0.9, 0.8, 0.6, 0.5, 0.4],  // pelvis
    [1.0, 1.0, 1.0, 1.0, 1.0],  // arm
    [0.95, 0.85, 0.7, 0.6, 0.5], // leg
];

/// The chance that a man whose wound leaves him able to walk goes back out of the fight (the
/// will to go on, docs/41 §4), by AIS 1..5, any region: the casualty returns every band reads
/// count the lightly wounded who walked to the rear among the wounded ("wounded, remained at
/// duty" is a small separate column: Mitchell and Smith, Casualties and Medical Statistics,
/// 1931; memory). Ranges kept in the ledger (N25): AIS 1 0.3-0.9, AIS 2 0.6-0.95; grade D.
const LEAVE_P: [f64; 5] = [0.5, 0.8, 0.95, 1.0, 1.0];

/// Pain's factor on his handling for a wound of `ais` in `region` that leaves him on his feet
/// (`PAIN_HANDLING`).
pub fn pain_handling(region: Region, ais: u8) -> f64 { PAIN_HANDLING[class(region) as usize][(ais.clamp(1, 5) - 1) as usize] }

/// The chance a man so wounded goes back (`LEAVE_P`).
pub fn leave_p(ais: u8) -> f64 { LEAVE_P[(ais.clamp(1, 5) - 1) as usize] }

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
            Mechanism::Shot => (&AIS_SHOT[c], SHOT_E_REF_J),
            // the agent alone sets these: no energy rule
            Mechanism::Burn => return sample_ais(&AIS_BURN, rng),
            Mechanism::Blast => return sample_ais(&AIS_BLAST, rng),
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

impl RegionalBody {
    /// A wound of severity `ais` from `hit`: bleeding, capacities, incapacitation (docs/17).
    fn inflict(&self, w: &mut World, hit: &Hit, ais: u8, rng: &mut Rng) {
        let t = w.t;
        let Some(p) = w.persons.get_mut(hit.victim.0 as usize) else { return };
        let c = class(hit.region);
        let (mut lo, mut hi) = BLEED[c as usize][ais as usize - 1];
        if ais == 3 && matches!(c, Class::Arm | Class::Leg) && rng.chance(P::MAJOR_VESSEL_P.v()) { lo = 5.0; hi = 15.0; }
        let mut bleed = lo * (hi / lo).powf(rng.f64());
        // A burn does not bleed: the plasma it weeps (~0.1 ml/s for 40 % of the body, Parkland's
        // 4 ml/kg/% a day) tells over hours, not in a fight (grade B physiology).
        let burn = hit.mechanism == Mechanism::Burn;
        if burn { bleed = 0.0 }
        p.body.wounds.push(Wound { region: hit.region, mechanism: hit.mechanism, ais, bleed_ml_s: bleed, haemostasis: 0.0, inflicted_at: t, energy_j: hit.energy_j, dressed: false });
        let mut events = vec![Event::Wounded { t, who: p.id, region: hit.region, ais }];

        if ais >= 6 {
            let b = &mut p.body;
            b.dead = true;
            b.died_at = Some(t);
            b.consciousness = Consciousness::Unconscious;
            b.capacities.none();
            events.push(Event::Died { t, who: p.id });
            w.log.events.extend(events);
            return;
        }

        let was_down = p.is_casualty();
        // Functional capacity loss.
        let caps = &mut p.body.capacities;
        let a = ais as usize - 1;
        // (a burn leaves his legs working: INCAP_BURN alone puts him down)
        if !burn {
            let (g, f) = GAIT[c as usize][a.min(4)];
            caps.gait = caps.gait.min(g);
            caps.mobility *= f;
        }
        match hit.region {
            Region::LegL | Region::LegR | Region::Pelvis => {}
            Region::ArmL => caps.arm_left *= [0.8, 0.4, 0.1, 0.0, 0.0][a.min(4)],
            Region::ArmR => caps.arm_right *= [0.8, 0.4, 0.1, 0.0, 0.0][a.min(4)],
            Region::Thorax | Region::Abdomen => {
                caps.arm_left *= (1.0 - 0.1 * ais as f64).max(0.2);
                caps.arm_right *= (1.0 - 0.1 * ais as f64).max(0.2);
            }
            Region::Head => if ais >= 3 { caps.vision *= 0.5; caps.hearing *= 0.7 },
            Region::Neck => if ais >= 3 { caps.arm_left *= 0.7; caps.arm_right *= 0.7 },
        }

        // Immediate incapacitation.
        if rng.chance(if burn { INCAP_BURN[a] } else { INCAP[c as usize][a] }) {
            let b = &mut p.body;
            if !burn && (matches!(c, Class::Head | Class::Neck) || (matches!(c, Class::Thorax | Class::Abdomen | Class::Pelvis) && ais >= 4)) {
                b.consciousness = Consciousness::Unconscious;
            } else if b.consciousness == Consciousness::Alert {
                b.consciousness = Consciousness::Impaired;
            }
            // down where he was hit: at most crawling, at half a sound man's crawl
            b.capacities.down(0.5);
            b.capacities.arm_left = b.capacities.arm_left.min(0.3);
            b.capacities.arm_right = b.capacities.arm_right.min(0.3);
            if !was_down { events.push(Event::Incapacitated { t, who: p.id }) }
        }
        w.log.events.extend(events);
    }
}

/// The energy that reaches the body through what covers the region struck (docs/29 §9.4,
/// `Body::cover`), or None when the blow or missile is stopped. `from`: where it came from.
/// With nothing worn this is `energy_j` and draws nothing from `rng`.
pub fn through_cover(p: &rb_core::person::Person, region: Region, mechanism: Mechanism, energy_j: f64, from: rb_core::V2, rng: &mut Rng) -> Option<f64> {
    through_cover_at(p, region, mechanism, energy_j, from, 0.0, rng)
}

/// As [`through_cover`], for a missile arriving at `obliquity` rad from the normal of the
/// surfaces of the region (docs/49 §4): a rigid item meets it with the share cos(obliquity) of
/// its energy and turns it aside with the chance `missile::glance_p` (stopped, nothing through).
/// At 0 this is `through_cover` draw for draw.
pub fn through_cover_at(p: &rb_core::person::Person, region: Region, mechanism: Mechanism, energy_j: f64, from: rb_core::V2, obliquity: f64, rng: &mut Rng) -> Option<f64> {
    if p.body.cover.is_empty() { return Some(energy_j) }
    let bit = 1u16 << Region::ALL.iter().position(|r| *r == region).unwrap_or(0);
    let bearing = (from - p.pos).angle();
    let off = rb_core::geom::angle_diff(bearing, p.facing).abs();
    let mut e = energy_j;
    for c in &p.body.cover {
        if c.regions & bit == 0 || off > c.arc_rad || !rng.chance(c.coverage) { continue }
        let stop = match mechanism { Mechanism::Blade | Mechanism::Blunt => c.stop_blade_j, _ => c.stop_missile_j };
        let oblique = c.rigid && obliquity > 0.0;
        if oblique && rng.chance(crate::missile::glance_p(obliquity)) { return None }
        let blow = e * (0.5 + rng.f64()) * if oblique { obliquity.cos() } else { 1.0 };
        if blow <= stop { return None }
        e = blow - stop;
    }
    Some(e)
}

impl BodyModel for RegionalBody {
    fn apply_hit(&self, w: &mut World, hit: &Hit, rng: &mut Rng) {
        let Some(p) = w.persons.get(hit.victim.0 as usize) else { return };
        if p.body.dead { return }
        // What he wears (docs/29 §9.4): a missile stopped by it does not wound. (A thrust is
        // weighed in the kernel's strike, before the hit is counted.)
        let mut energy_j = hit.energy_j;
        if !p.body.cover.is_empty() && !matches!(hit.mechanism, Mechanism::Blade) {
            let shooter = w.persons.get(hit.shooter.0 as usize);
            let from = shooter.map_or(p.pos, |s| s.pos);
            // A missile on a high arc (a weapon aimed by elevation, docs/49 §4) comes down on the
            // upright faces of the trunk and limbs at its angle of descent at that range; the
            // helm's curve gives every angle whatever the arrival (the draw of how square it
            // lands). A flat-shooting weapon's descent (under ~2 deg within its ranges) is not
            // weighed.
            let wt = shooter.and_then(|s| s.kit.weapon.as_ref()).map(|ws| w.catalogue.weapon(ws.ty));
            let obliquity = match wt {
                Some(wt) if hit.mechanism == Mechanism::Bullet && crate::missile::by_elevation(wt) && hit.region != Region::Head => crate::missile::arc_table(wt).descent(hit.range_m),
                _ => 0.0,
            };
            match through_cover_at(p, hit.region, hit.mechanism, hit.energy_j, from, obliquity, rng) { Some(e) => energy_j = e, None => return }
        }
        let ais = self.severity(hit.region, hit.mechanism, energy_j, rng);
        self.inflict(w, hit, ais, rng);
    }

    fn apply_wound(&self, w: &mut World, hit: &Hit, ais: u8, rng: &mut Rng) {
        let Some(p) = w.persons.get(hit.victim.0 as usize) else { return };
        if p.body.dead { return }
        self.inflict(w, hit, ais.clamp(1, 6), rng);
    }

    fn physiology(&self, w: &mut World, dt: f64) {
        let t = w.t;
        let (seed, tick) = (w.seed, w.tick);
        for p in w.persons.iter_mut() {
            let b = &mut p.body;
            if b.dead { continue }
            // Hearing recovery. (Fatigue is booked with energy, at rest and on the move, by
            // rb-sim `physique::book`: recovery below critical power, docs/19.)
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
                // (a burn's death is burn shock over hours: not in this hazard)
                if wd.ais == 5 && wd.mechanism != Mechanism::Burn { ais5 += 1 }
            }
            b.blood_ml = b.blood_ml.max(0.0);
            let loss = b.blood_loss_fraction();

            // Mobility (and arm use) capped by blood loss.
            let onset = P::LOSS_MOBILITY_ONSET.v();
            let cap = if loss <= onset { 1.0 }
                else if loss <= P::LOSS_UNCONSCIOUS.v() { 1.0 - 0.8 * (loss - onset) / (P::LOSS_UNCONSCIOUS.v() - onset) }
                else { (0.2 * (P::LOSS_DEATH.v() - loss) / (P::LOSS_DEATH.v() - P::LOSS_UNCONSCIOUS.v())).max(0.0) };
            b.capacities.mobility = b.capacities.mobility.min(cap);
            b.capacities.gait = b.capacities.gait.min(loss_gait(loss));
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
