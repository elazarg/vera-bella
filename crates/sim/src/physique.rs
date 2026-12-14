//! Physique: each man's body mass, fitness and load, and what they do to his work (docs/19).
//!
//! **The record** (rb-core `Physio`, `Load`): body mass, aerobic capacity (VO2max), anaerobic
//! work capacity above critical power (W'), and two states: `fatigue`, the fraction of W' used
//! (seconds to minutes: rushes, the breath, the shaking hold), and `endurance`, the fraction of
//! the time he could keep up his work rate already spent at it (minutes to hours: the march).
//!
//! **The model** ([`metabolic_w`], [`book`]): the metabolic rate of what he is doing (Pandolf
//! for walking with a load, a running cost above the walk-run transition, lying still) is booked
//! as energy, and drives both states:
//! - above his critical power (`CP_FRACTION` of VO2max) W' is spent at the excess; below it, it
//!   recovers with the time constant W'/(CP − P) (Skiba et al. 2015): the further below, the
//!   faster, so lying recovers faster than standing under a load, and a slow walk still recovers;
//! - a work rate that is the fraction `a` of VO2max can be kept up for
//!   `5700 · 10^(−3.1 a)` minutes (Bink 1962: 8 h at 35 %, 1 h at 64 %); `endurance` fills at
//!   the inverse of that time, with the rate capped at CP (above it the excess is W''s: Bink's
//!   law extrapolated past VO2max would spend a sixth of a man's endurance in a 5-s rush), and
//!   recovers slowly below `ENDURANCE_REST_FRACTION`.
//!
//! Effects ([`speed_factor`], [`rise_factor`], [`climb_factor`]; the aim through `fatigue` in
//! rb-effects `ballistics`): load relative to body mass and both states slow him; load slows
//! rising from the prone and climbing. The same functions serve the entity tier (kernel
//! `movement`) and the element tier (`fidelity::element_step`), so energy, fatigue and
//! endurance are booked by one law at both fidelities (P9).
//!
//! **The pack** ([`PackPhysique`]): distributions of mass, VO2max and W' by troop quality
//! (`[physique.<quality>]` in pack.toml), the load besides weapons and rounds, per role, and the
//! rule that gives the heavy roles to the stronger men (`[load]` in org/roles.toml). Men are
//! drawn as they are built (`scenario::Builder::person`); [`assign`] then shares crew ammunition
//! among a crew and hands out the physiques within each unit by load (`scenario::all`).
use rb_core::data::{Grade, Param};
use rb_core::org::Billet;
use rb_core::person::{Pace, Person, Physio, Posture};
use rb_core::{Rng, World};

const fn p(v: f64, unit: &'static str, g: Grade, s: &'static str) -> Param { Param::new(v, unit, g, s) }

// ------------------------------------------------------------------ parameters

/// Energy of a litre of oxygen, kJ.
pub const O2_KJ_PER_L: Param = p(20.9, "kJ/L", Grade::A, "energy equivalent of O2 at a mixed-diet RQ ~0.85 (20.1 fat ... 21.1 carbohydrate)");
/// Critical power as a fraction of VO2max: the highest rate sustained without spending W'.
pub const CP_FRACTION: Param = p(0.75, "1", Grade::D, "critical power at 70-80 % of VO2max in active men (Poole et al. 2016, MSSE 48:2320 review; Jones et al. 2010, MSSE 42:1876); one value for all");
/// Bink's law of acceptable work duration: t = T0 · 10^(−SLOPE · a) min at the fraction `a` of VO2max.
pub const BINK_T0_MIN: Param = p(5700.0, "min", Grade::B, "Bink 1962, Ergonomics 5:25 (a = (log 5700 − log t)/3.1): 8 h at 35 %, 1 h at 64 % of VO2max; industrial and laboratory work, not soldiers");
pub const BINK_SLOPE: Param = p(3.1, "1", Grade::B, "Bink 1962 (as BINK_T0_MIN)");
/// Below this fraction of VO2max endurance recovers instead of being spent.
pub const ENDURANCE_REST_FRACTION: Param = p(0.30, "1", Grade::D, "a little under Bink's 8-h level (35 %): standing, sitting, lying, slow work");
/// Time constant of the recovery of endurance at rest, s.
pub const ENDURANCE_REST_TAU: Param = p(2400.0, "s", Grade::D, "estimate: a 10-min halt in each hour of march (FM 21-18) gives back about a fifth of what the hour used");
/// Endurance above this starts to slow him, down to `1 − ENDURANCE_SLOW` when it is spent.
pub const ENDURANCE_SLOW_FROM: Param = p(0.5, "1", Grade::D, "estimate");
pub const ENDURANCE_SLOW: Param = p(0.4, "1", Grade::D, "estimate: a spent man still walks, at about 60 % of his pace (stragglers)");
/// Speed lost per unit of fatigue (W' used).
pub const FATIGUE_SLOW: Param = p(0.4, "1", Grade::D, "the kernel's earlier law, kept (1 − 0.4 f)");
/// Walk-run transition: Pandolf's walking equation below, a running cost above, m/s.
pub const WALK_RUN_MPS: Param = p(2.2, "m/s", Grade::B, "Pandolf et al. 1977 was fitted to walking (to ~1.8 m/s); the preferred walk-run transition is ~2.0-2.2 m/s (Hreljac 1993, J Biomech 26:63)");
/// Net cost of running per kg of body and load and per metre, J/(kg·m).
pub const RUN_COST: Param = p(3.3, "J/(kg·m)", Grade::D, "joins Pandolf at WALK_RUN_MPS; net cost of running 3.3-4.2 J/(kg·m) (Margaria et al. 1963, J Appl Physiol 18:367; di Prampero 1986)");
/// Metabolic rate lying still, W per kg of body mass (the load lies on the ground).
pub const LYING_W_PER_KG: Param = p(1.2, "W/kg", Grade::B, "about 1 MET (3.5 ml O2/kg/min = 1.2 W/kg; Ainsworth et al. 2011 compendium, lying quietly 1.0-1.3 MET)");
/// Terrain factor of Pandolf's equation used everywhere (1.0 treadmill, 1.1 dirt road, 1.2 light brush).
pub const TERRAIN_ETA: Param = p(1.2, "1", Grade::B, "Pandolf et al. 1977 / Soule & Goldman 1972 terrain coefficients; one value for open country (the kernel's earlier value)");
/// Crawling costs this many times the walking rate at the same speed.
pub const CRAWL_COST: Param = p(3.0, "1", Grade::D, "the kernel's earlier factor (crawling costs far more per metre)");
/// Load that costs no speed, as a fraction of body mass; above it speed falls by `LOAD_SLOW` per unit.
pub const LOAD_FREE_FRACTION: Param = p(0.29, "1", Grade::T, "the kernel's earlier law (−0.8 % per kg above 20 kg) for a 70-kg man, made relative to body mass; Lothian 1921 and the 1/3-of-body-mass guidance (Knapik et al. 2004, Mil Med 169:45)");
pub const LOAD_SLOW: Param = p(0.56, "1", Grade::T, "as LOAD_FREE_FRACTION (0.008/kg × 70 kg)");
/// Rising from the prone and climbing take longer by this per unit of load fraction above
/// `LOAD_FREE_FRACTION`, and by `FATIGUE_SLOW` at full fatigue.
pub const LOAD_AGILITY: Param = p(1.0, "1", Grade::D, "estimate of the size; direction from loaded rush and obstacle-course trials (Knapik et al. 2004; Treloar & Billing 2011, Mil Med 176:1027): a 20-kg load slows a 3-5 s rush from the prone by roughly a fifth to a third");

/// Rising from the prone to standing lifts body and load's centre of mass by this, m.
pub const RISE_LIFT_M: Param = p(0.85, "m", Grade::D, "centre of mass ~0.15 m lying, ~1.0 m standing (anthropometric proportions)");
/// Efficiency of muscle doing positive work (rising, accelerating into a rush).
pub const MUSCLE_EFFICIENCY: Param = p(0.25, "1", Grade::B, "efficiency of positive work ~0.25 (Margaria 1968, Int Z angew Physiol 25:339; Whipp & Wasserman 1969)");

pub fn all() -> Vec<(&'static str, Param)> {
    vec![("O2_KJ_PER_L", O2_KJ_PER_L), ("CP_FRACTION", CP_FRACTION), ("BINK_T0_MIN", BINK_T0_MIN), ("BINK_SLOPE", BINK_SLOPE),
        ("ENDURANCE_REST_FRACTION", ENDURANCE_REST_FRACTION), ("ENDURANCE_REST_TAU", ENDURANCE_REST_TAU), ("ENDURANCE_SLOW_FROM", ENDURANCE_SLOW_FROM),
        ("ENDURANCE_SLOW", ENDURANCE_SLOW), ("FATIGUE_SLOW", FATIGUE_SLOW), ("WALK_RUN_MPS", WALK_RUN_MPS), ("RUN_COST", RUN_COST),
        ("LYING_W_PER_KG", LYING_W_PER_KG), ("TERRAIN_ETA", TERRAIN_ETA), ("CRAWL_COST", CRAWL_COST), ("LOAD_FREE_FRACTION", LOAD_FREE_FRACTION),
        ("LOAD_SLOW", LOAD_SLOW), ("LOAD_AGILITY", LOAD_AGILITY), ("RISE_LIFT_M", RISE_LIFT_M), ("MUSCLE_EFFICIENCY", MUSCLE_EFFICIENCY)]
}

// ------------------------------------------------------------------ the model

/// Metabolic rate on foot, W: Pandolf, Givoni & Goldman 1977 while walking (m body kg, l load
/// kg, v m/s, grade %, eta terrain factor); above `WALK_RUN_MPS` the speed term is a running
/// cost per metre, joined to Pandolf at the transition (Pandolf's v² term would double the cost
/// of a 4 m/s rush).
pub fn gait_w(m: f64, l: f64, v: f64, grade_pct: f64, eta: f64) -> f64 {
    let vt = WALK_RUN_MPS.v();
    let speed = if v <= vt { 1.5 * v * v } else { 1.5 * vt * vt + RUN_COST.v() * (v - vt) };
    1.5 * m + 2.0 * (m + l) * (l / m).powi(2) + eta * (m + l) * (speed + 0.35 * v * grade_pct)
}

/// A man's metabolic rate going at `v` m/s up `grade_pct` (crawling or not), W. Lying still,
/// his load rests on the ground; standing or kneeling still, he bears only what he wears
/// (`Load::equipment_kg`): weapons, boxes and role equipment are set down or on their mounts
/// (an emplaced MG 08 is not held by its gunner).
pub fn metabolic_w(p: &Person, v: f64, grade_pct: f64, crawling: bool) -> f64 {
    let m = p.physio.mass_kg;
    if v <= 0.0 {
        if p.posture == Posture::Prone || !p.body.can_act() { return LYING_W_PER_KG.v() * m }
        return gait_w(m, p.kit.load.equipment_kg.min(p.kit.carried_kg), 0.0, 0.0, TERRAIN_ETA.v());
    }
    let w = gait_w(m, p.kit.carried_kg, v, grade_pct.max(0.0), TERRAIN_ETA.v());
    if crawling { CRAWL_COST.v() * w } else { w }
}

/// His maximal aerobic power, W (VO2max as metabolic power).
pub fn vo2max_w(ph: &Physio) -> f64 { ph.vo2max * ph.mass_kg / 1000.0 * O2_KJ_PER_L.v() * 1000.0 / 60.0 }
/// His critical power, W.
pub fn cp_w(ph: &Physio) -> f64 { CP_FRACTION.v() * vo2max_w(ph) }

/// How long a man can keep up the fraction `a` of his VO2max, s (Bink 1962).
pub fn endurance_s(a: f64) -> f64 { 60.0 * BINK_T0_MIN.v() * 10f64.powf(-BINK_SLOPE.v() * a) }

/// Book `watts` for `dt` seconds: energy, W' (fatigue) and endurance. Exact for a constant rate
/// over the step, so a coarse step of 1 s books what ten fine steps of 0.1 s do.
pub fn book(ph: &mut Physio, watts: f64, dt: f64) { book_with(ph, watts, dt, cp_w(ph), 1.0) }

/// `book` at critical power `cp` W, with W' recovering `recovery_k` times slower than the human
/// law (a horse, rb-sim `kernel/cavalry`, docs/22: the same laws with the animal's own CP, W' and
/// VO2max; `book` is this with the man's CP and 1).
pub fn book_with(ph: &mut Physio, watts: f64, dt: f64, cp: f64, recovery_k: f64) {
    ph.energy_kj += watts * dt / 1000.0;
    let wp = ph.w_prime_kj * 1000.0;
    if watts > cp { ph.fatigue = (ph.fatigue + (watts - cp) * dt / wp).min(1.0) }
    else if recovery_k == 1.0 { ph.fatigue *= (-dt * (cp - watts) / wp).exp() } // Skiba et al. 2015: tau = W' / (CP − P)
    else { ph.fatigue *= (-dt * (cp - watts) / (wp * recovery_k)).exp() }
    // Bink's law is one of sustained (aerobic) work: the rate above CP is W''s, not endurance's.
    let a = watts.min(cp) / vo2max_w(ph);
    if a <= ENDURANCE_REST_FRACTION.v() { ph.endurance *= (-dt / ENDURANCE_REST_TAU.v()).exp() }
    else { ph.endurance = (ph.endurance + dt / endurance_s(a)).min(1.0) }
}

/// Metabolic work of getting up from the prone with his load, kJ: lifting body and load by
/// `RISE_LIFT_M`, and, getting up into a rush, their kinetic energy at speed `v` (0 otherwise),
/// at `MUSCLE_EFFICIENCY`. A burst far above any steady rate: what CP does not supply over the
/// rise comes from W' ([`book_work`]). What makes repeated short rushes tiring beyond their running cost.
pub fn rise_work_kj(p: &Person, v: f64) -> f64 {
    (p.physio.mass_kg + p.kit.carried_kg) * (9.81 * RISE_LIFT_M.v() + 0.5 * v * v) / MUSCLE_EFFICIENCY.v() / 1000.0
}

/// Book a burst of `kj` metabolic work done over `over_s` seconds: all of it as energy, the
/// part above what his critical power supplies in that time from W'.
pub fn book_work(ph: &mut Physio, kj: f64, over_s: f64) {
    ph.energy_kj += kj;
    let anaerobic = (kj - cp_w(ph) * over_s / 1000.0).max(0.0);
    ph.fatigue = (ph.fatigue + anaerobic / ph.w_prime_kj).min(1.0);
}

/// Speed multiplier shared by individual walkers and columns. Grade is rise/run.
/// The existing Tobler adaptation is normalised on level ground and capped at 1.
pub(crate) fn slope_factor(grade: f64) -> f64 {
    ((-3.5 * (grade + 0.05).abs()).exp() / (-0.175f64).exp()).min(1.0)
}

/// The load slowing factor: 1 up to `LOAD_FREE_FRACTION` of body mass, then `LOAD_SLOW` per unit.
pub fn load_factor(p: &Person) -> f64 {
    (1.0 - LOAD_SLOW.v() * (p.kit.carried_kg / p.physio.mass_kg - LOAD_FREE_FRACTION.v()).max(0.0)).clamp(0.5, 1.0)
}

/// What load, fatigue and spent endurance leave of his speed at `pace` (crawling: no load
/// factor). Wounds (`mobility`), slope and ground are the kernel's.
pub fn speed_factor(p: &Person, pace: Pace) -> f64 {
    let load = if pace == Pace::Crawl { 1.0 } else { load_factor(p) };
    let e = ((p.physio.endurance - ENDURANCE_SLOW_FROM.v()) / (1.0 - ENDURANCE_SLOW_FROM.v())).clamp(0.0, 1.0);
    load * (1.0 - FATIGUE_SLOW.v() * p.physio.fatigue) * (1.0 - ENDURANCE_SLOW.v() * e)
}

/// Agility: how much longer rising from the prone or climbing takes him (≥ 1 for a fresh man
/// under the free load), by load fraction above the free one and fatigue.
pub fn agility_factor(p: &Person) -> f64 {
    (1.0 + LOAD_AGILITY.v() * (p.kit.carried_kg / p.physio.mass_kg - LOAD_FREE_FRACTION.v()).max(0.0)) / (1.0 - FATIGUE_SLOW.v() * p.physio.fatigue)
}

// ------------------------------------------------------------------ the pack

/// A normal distribution, clamped, with its provenance.
#[derive(Clone, Debug)]
pub struct Dist { pub mean: f64, pub sd: f64, pub min: f64, pub max: f64, pub grade: Grade, pub source: &'static str }
impl Dist {
    const fn new(mean: f64, sd: f64, min: f64, max: f64, source: &'static str) -> Dist { Dist { mean, sd, min, max, grade: Grade::D, source } }
    pub fn at(&self, z: f64) -> f64 { (self.mean + self.sd * z).clamp(self.min, self.max) }
}

/// The physique of a troop quality.
#[derive(Clone, Debug)]
pub struct Build { pub mass_kg: Dist, pub vo2max: Dist, pub w_prime_kj: Dist }

/// Load of a role besides weapons and rounds.
#[derive(Clone, Debug)]
pub struct RoleLoad { pub role: Billet, pub kg: f64, pub crew_ammo_share: f64 }

/// A pack's physique and load data.
#[derive(Clone, Debug)]
pub struct PackPhysique {
    /// By troop quality name (`trained`, `green`, `veteran`); `trained` must be given.
    pub builds: Vec<(&'static str, Build)>,
    /// Clothing and personal equipment of the fighting load, kg.
    pub equipment_kg: f64,
    /// Added for an approach march (pack, blanket, rations), kg.
    pub approach_kg: f64,
    pub roles: Vec<RoleLoad>,
    /// The fighting (and approach-march) load of an army that carries another than the pack's
    /// (`[load.army.<army id>]`, docs/06 §3.15: the peltasts beside the hoplites): (army id,
    /// equipment_kg, approach_kg). An army not listed carries `equipment_kg` and `approach_kg`.
    pub armies: Vec<(&'static str, f64, f64)>,
    /// Roles chosen for other reasons than physique (leaders), left out of the selection.
    pub exempt: Vec<Billet>,
    /// Weights of body mass and VO2max (as z-scores within the unit) in the selection, and the
    /// sd of the noise added to it (an imperfect choice).
    pub w_mass: f64,
    pub w_vo2: f64,
    pub noise_sd: f64,
}

/// What a pack without `[physique]` and `[load]` gets: the 1944 values before this model
/// (body mass 70 ± 7 kg, 15 kg of equipment) and a trained man's fitness; no selection.
pub fn fallback() -> PackPhysique {
    let b = Build { mass_kg: Dist::new(70.0, 7.0, 55.0, 95.0, "fallback"), vo2max: Dist::new(48.0, 5.0, 35.0, 62.0, "fallback"), w_prime_kj: Dist::new(80.0, 16.0, 40.0, 130.0, "fallback") };
    PackPhysique { builds: vec![("trained", b)], equipment_kg: 15.0, approach_kg: 0.0, roles: vec![], armies: vec![], exempt: vec![], w_mass: 0.0, w_vo2: 0.0, noise_sd: 0.0 }
}

impl PackPhysique {
    /// The build of a troop quality (its preset name), else `trained`'s.
    pub fn build(&self, quality: Option<&str>) -> &Build {
        quality.and_then(|q| self.builds.iter().find(|b| b.0 == q)).or_else(|| self.builds.iter().find(|b| b.0 == "trained")).map(|b| &b.1).expect("physique: no trained build")
    }
    pub fn role(&self, b: Billet) -> Option<&RoleLoad> { self.roles.iter().find(|r| r.role == b) }
    /// (equipment_kg, approach_kg) of a man of army `army` (an `[army.<id>]` id).
    pub fn load_of(&self, army: &str) -> (f64, f64) { self.armies.iter().find(|a| a.0 == army).map_or((self.equipment_kg, self.approach_kg), |a| (a.1, a.2)) }
}

/// Read `[physique]` (pack.toml) and `[load]` (org/roles.toml) of a pack; neither: [`fallback`].
pub fn load(pack: &'static rb_data::Pack) -> Result<PackPhysique, rb_data::Error> {
    use rb_data::read;
    let e = |s: String| rb_data::Error(s);
    let (ph, ld) = (pack.root.get("physique"), pack.root.get("load"));
    if ph.is_none() && ld.is_none() { return Ok(fallback()) }
    let mut out = fallback();
    if let Some(ph) = ph {
        let ph = ph.as_table().ok_or_else(|| e("physique: expected a table".into()))?;
        out.builds.clear();
        for q in ph.keys() {
            let ctx = format!("physique.{q}");
            let t = read::table(ph, q, "physique")?;
            read::only(t, &["mass_kg", "vo2max", "w_prime_kj"], &ctx)?;
            let dist = |k: &str, unit: &str| -> Result<Dist, rb_data::Error> {
                let ctx = format!("{ctx}.{k}");
                let d = read::table(t, k, &ctx)?;
                read::only(d, &["mean", "sd", "min", "max", "unit", "grade", "source"], &ctx)?;
                let u = read::string(d, "unit", &ctx)?;
                if u != unit { return Err(e(format!("{ctx}: unit {u:?}, expected {unit:?}"))) }
                let dd = Dist { mean: read::num(d, "mean", &ctx)?, sd: read::num(d, "sd", &ctx)?, min: read::num(d, "min", &ctx)?, max: read::num(d, "max", &ctx)?,
                    grade: read::grade(read::string(d, "grade", &ctx)?, &ctx)?, source: read::string(d, "source", &ctx)? };
                if !(dd.min <= dd.mean && dd.mean <= dd.max && dd.sd >= 0.0) { return Err(e(format!("{ctx}: needs min <= mean <= max and sd >= 0"))) }
                Ok(dd)
            };
            out.builds.push((q, Build { mass_kg: dist("mass_kg", "kg")?, vo2max: dist("vo2max", "ml/kg/min")?, w_prime_kj: dist("w_prime_kj", "kJ")? }));
        }
        if !out.builds.iter().any(|b| b.0 == "trained") { return Err(e("physique: no [physique.trained]".into())) }
    }
    if let Some(ld) = ld {
        let ld = ld.as_table().ok_or_else(|| e("load: expected a table".into()))?;
        read::only(ld, &["equipment_kg", "approach_kg", "role", "army", "selection"], "load")?;
        let kg = |t: &'static rb_data::Table, k: &str, ctx: &str| -> Result<f64, rb_data::Error> {
            let p = read::param(t, k, None, &|_| None, ctx)?;
            if p.unit != "kg" { return Err(e(format!("{ctx}.{k}: unit {:?}, expected \"kg\"", p.unit))) }
            Ok(p.value)
        };
        out.equipment_kg = kg(ld, "equipment_kg", "load")?;
        out.approach_kg = if ld.get("approach_kg").is_some() { kg(ld, "approach_kg", "load")? } else { 0.0 };
        if ld.get("role").is_some() {
            let rt = read::table(ld, "role", "load")?;
            for name in rt.keys() {
                let ctx = format!("load.role.{name}");
                let role = Billet::from_name(name).ok_or_else(|| e(format!("{ctx}: no role {name}")))?;
                let t = read::table(rt, name, "load.role")?;
                read::only(t, &["kg", "crew_ammo_share"], &ctx)?;
                let k = if t.get("kg").is_some() { kg(t, "kg", &ctx)? } else { 0.0 };
                let share = if t.get("crew_ammo_share").is_some() { read::param(t, "crew_ammo_share", None, &|_| None, &ctx)?.value } else { 0.0 };
                if !(0.0..=1.0).contains(&share) { return Err(e(format!("{ctx}.crew_ammo_share: not in 0..1"))) }
                if share > 0.0 && role.traits().assistant_to.is_none() { return Err(e(format!("{ctx}: crew_ammo_share on a role that serves no gunner (roles: assistant_to)"))) }
                out.roles.push(RoleLoad { role, kg: k, crew_ammo_share: share });
            }
        }
        if ld.get("army").is_some() {
            let at = read::table(ld, "army", "load")?;
            let armies = pack.table("army");
            for id in at.keys() {
                let ctx = format!("load.army.{id}");
                if armies.and_then(|a| a.get(id)).is_none() { return Err(e(format!("{ctx}: no [army.{id}] in this pack"))) }
                let t = read::table(at, id, "load.army")?;
                read::only(t, &["equipment_kg", "approach_kg"], &ctx)?;
                let eq = kg(t, "equipment_kg", &ctx)?;
                let ap = if t.get("approach_kg").is_some() { kg(t, "approach_kg", &ctx)? } else { out.approach_kg };
                out.armies.push((id, eq, ap));
            }
        }
        if ld.get("selection").is_some() {
            let s = read::table(ld, "selection", "load")?;
            let ctx = "load.selection";
            read::only(s, &["exempt", "mass_weight", "vo2max_weight", "noise_sd"], ctx)?;
            for v in read::array(s, "exempt", ctx)? {
                let n = v.as_str().ok_or_else(|| e(format!("{ctx}.exempt: expected role names")))?;
                out.exempt.push(Billet::from_name(n).ok_or_else(|| e(format!("{ctx}.exempt: no role {n}")))?);
            }
            out.w_mass = read::param(s, "mass_weight", None, &|_| None, ctx)?.value;
            out.w_vo2 = read::param(s, "vo2max_weight", None, &|_| None, ctx)?.value;
            out.noise_sd = read::param(s, "noise_sd", None, &|_| None, ctx)?.value;
        }
    }
    Ok(out)
}

/// Rng stream tag of the physique draws (beside rb-core `tag::SETUP`).
const PHYSIQUE: u64 = 0x5048_5953;

/// A man's physique, drawn from the build: `z_mass` is the setup stream's draw for his body
/// mass (kept where the mass was drawn before this model, so the rest of the setup stream is
/// unchanged); VO2max and W' from their own stream for the man.
pub fn draw(b: &Build, z_mass: f64, seed: u64, id: u32) -> Physio {
    let mut r = Rng::stream(seed, &[rb_core::rng::tag::SETUP, PHYSIQUE, id as u64]);
    let (zv, zw) = (r.normal(), r.normal());
    Physio { mass_kg: b.mass_kg.at(z_mass), energy_kj: 0.0, fatigue: 0.0, vo2max: b.vo2max.at(zv), w_prime_kj: b.w_prime_kj.at(zw), endurance: 0.0 }
}

/// Force generation, after a world is built: in each unit, (1) the crew mates of a gunner take
/// their share of his spare rounds' mass (`crew_ammo_share`), (2) the physiques of the men not
/// `exempt` are handed out by load, heaviest load to the strongest (body mass and VO2max as
/// z-scores within the unit, weighted, plus noise). Nothing else of a man changes.
pub fn assign(w: &mut World, ph: &PackPhysique) {
    for ui in 0..w.units.len() {
        let members = w.units[ui].members.clone();
        // (1) crew ammunition
        for &g in &members {
            let gp = w.person(g);
            if gp.billet.traits().crew_number != Some(0) { continue }
            let Some(ws) = gp.kit.weapon.as_ref() else { continue };
            let spare_kg = ws.spare as f64 * w.catalogue.weapon(ws.ty).cartridge_kg.v();
            let gb = gp.billet;
            for &m in &members {
                let share = ph.role(w.person(m).billet).map_or(0.0, |r| r.crew_ammo_share);
                if m == g || share <= 0.0 || w.person(m).billet.traits().assistant_to != Some(gb) { continue }
                let kg = share * spare_kg;
                let mp = w.person_mut(m); mp.kit.carried_kg += kg; mp.kit.load.crew_ammo_kg += kg;
                let gp = w.person_mut(g); gp.kit.carried_kg -= kg; gp.kit.load.mates_ammo_kg += kg;
            }
        }
        // (2) selection
        if ph.w_mass == 0.0 && ph.w_vo2 == 0.0 { continue }
        let pool: Vec<_> = members.iter().copied().filter(|&m| !ph.exempt.contains(&w.person(m).billet)).collect();
        if pool.len() < 2 { continue }
        let stats = |f: &dyn Fn(&Physio) -> f64| {
            let n = pool.len() as f64;
            let mean = pool.iter().map(|&m| f(&w.person(m).physio)).sum::<f64>() / n;
            let sd = (pool.iter().map(|&m| (f(&w.person(m).physio) - mean).powi(2)).sum::<f64>() / n).sqrt().max(1e-9);
            (mean, sd)
        };
        let (mm, ms) = stats(&|p| p.mass_kg);
        let (vm, vs) = stats(&|p| p.vo2max);
        let mut r = Rng::stream(w.seed, &[rb_core::rng::tag::SETUP, PHYSIQUE, 1 << 32 | ui as u64]);
        let mut phys: Vec<(f64, Physio)> = pool.iter().map(|&m| {
            let p = &w.person(m).physio;
            (ph.w_mass * (p.mass_kg - mm) / ms + ph.w_vo2 * (p.vo2max - vm) / vs + ph.noise_sd * r.normal(), p.clone())
        }).collect();
        phys.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut by_load = pool.clone();
        by_load.sort_by(|&a, &b| w.person(b).kit.carried_kg.total_cmp(&w.person(a).kit.carried_kg).then(a.0.cmp(&b.0)));
        for (m, (_, p)) in by_load.into_iter().zip(phys) { w.person_mut(m).physio = p; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn man(mass: f64) -> Physio { Physio::new(mass) }

    /// Bink's law at its anchor points.
    #[test]
    fn bink_anchor_points() {
        assert!((endurance_s(0.347) / 3600.0 - 8.0).abs() < 0.1, "{}", endurance_s(0.347) / 3600.0);
        assert!((endurance_s(0.638) / 60.0 - 60.0).abs() < 1.5);
    }

    /// The running branch joins Pandolf at the transition and costs less than Pandolf's v² above it.
    #[test]
    fn gait_is_continuous() {
        let vt = WALK_RUN_MPS.v();
        let (a, b) = (gait_w(70.0, 25.0, vt - 1e-9, 0.0, 1.2), gait_w(70.0, 25.0, vt + 1e-9, 0.0, 1.2));
        assert!((a - b).abs() < 1e-3);
        assert!(gait_w(70.0, 25.0, 4.2, 0.0, 1.2) < crate::kernel::pandolf_w(70.0, 25.0, 4.2, 0.0, 1.2) * 0.7);
    }

    /// W' recovers faster the further below CP: lying (1.2 W/kg) faster than standing under a load.
    #[test]
    fn recovery_faster_lying_than_standing() {
        let (mut lying, mut standing) = (man(70.0), man(70.0));
        lying.fatigue = 0.8; standing.fatigue = 0.8;
        for _ in 0..600 { book(&mut lying, LYING_W_PER_KG.v() * 70.0, 0.1); book(&mut standing, gait_w(70.0, 35.0, 0.0, 0.0, 1.2), 0.1); }
        assert!(lying.fatigue < standing.fatigue && standing.fatigue < 0.8 * 0.7, "{} {}", lying.fatigue, standing.fatigue);
    }

    /// One coarse step books what ten fine steps book at a constant rate.
    #[test]
    fn coarse_step_matches_fine() {
        for watts in [90.0, 500.0, 1500.0] {
            let (mut a, mut b) = (man(72.0), man(72.0));
            a.fatigue = 0.3; b.fatigue = 0.3; a.endurance = 0.2; b.endurance = 0.2;
            for _ in 0..10 { book(&mut a, watts, 0.1) }
            book(&mut b, watts, 1.0);
            assert!((a.energy_kj - b.energy_kj).abs() < 1e-9 && (a.fatigue - b.fatigue).abs() < 1e-9 && (a.endurance - b.endurance).abs() < 1e-9, "{watts}");
        }
    }
}
