//! Pinned as the man's own appraisal (docs/10 §6): the fine model of the `Pinned` state.
//!
//! The coarse model (docs/10 §1) pins a man when his suppression S, the decaying sum of the
//! rounds that came near him, passes PIN_ON (times the leader, rally and assault factors), and
//! releases him below PIN_OFF. The fine model keeps that structure and those factors and scales
//! S by g, his appraisal of what getting up would cost him against what staying down costs:
//!
//! - fire aimed at him (rounds within AIMED_MISS_M) follows the man who moves; area fire does not;
//! - cover within a short rush shortens the exposure of getting up to the dash to it;
//! - an Assault or Move order he is carrying out, and comrades round him on the move toward the
//!   enemy, urge him up;
//! - fatigue (docs/19) makes rising and rushing slower and dearer; fear (stress) makes the danger
//!   look larger.
//!
//! Each factor is 1 in the reference situation (in the open with no cover within a rush, fire
//! half aimed at him, no task, no comrade moving, fresh, calm), so there g = 1 and the two models
//! decide alike. Invariants the two share (tested in `tests`): no fire, no pin; pinned only above
//! the same threshold of g S, released below the same lower one, so the release after the fire
//! stops comes at most SUPP_TAU_S ln(PIN_G_MAX) later or SUPP_TAU_S ln(1/PIN_G_MIN) sooner; g is
//! bounded; more fire never unpins; what Pinned makes him do (stay down, crawl; the kernel's
//! refusals) is the same.
//!
//! The choice is recorded (`Nerve::choice`): pinned, he stays down or crawls to cover within
//! PIN_CRAWL_M; not pinned and under fire, he fights from the cover he is in, bounds to cover
//! within PIN_RUSH_M, or goes on.
use crate::params as k;
use rb_core::person::PinChoice;

/// What the appraisal reads: his own percepts, belief, body and surroundings (P3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inputs {
    /// Suppression S, and the part of it from rounds aimed at him.
    pub suppression: f64,
    pub aimed: f64,
    /// Behind a parapet toward the threat or in a hole (the nerve step's `protected`).
    pub in_cover: bool,
    /// Distance to the nearest cover from the threat, if within PIN_RUSH_M (not in cover).
    pub cover_m: Option<f64>,
    /// 1 while he carries out an Assault or Move order, else 0.
    pub urgency: f64,
    /// Share of the friends he sees near him on the move toward the enemy.
    pub comrades_moving: f64,
    /// docs/19 fatigue (0..1) and stress (0..1).
    pub fatigue: f64,
    pub stress: f64,
}

impl Inputs {
    /// The reference situation at suppression `s`: g = 1.
    pub fn reference(s: f64) -> Inputs { Inputs { suppression: s, aimed: 0.5 * s, in_cover: false, cover_m: None, urgency: 0.0, comrades_moving: 0.0, fatigue: 0.0, stress: 0.0 } }
}

/// The aimed share of his suppression (0.5, the reference, when there is none).
fn aimed_share(i: &Inputs) -> f64 { if i.suppression > 1e-9 { (i.aimed / i.suppression).clamp(0.0, 1.0) } else { 0.5 } }

/// The factor g on suppression (1 in the reference situation), within [PIN_G_MIN, PIN_G_MAX].
pub fn factor(i: &Inputs) -> f64 {
    let g_aim = 1.0 + k::PIN_AIM_K.v() * (aimed_share(i) - 0.5);
    let g_cover = match i.cover_m {
        Some(d) if !i.in_cover && d <= k::PIN_RUSH_M.v() => {
            let rise = k::PIN_RISE_S.v() * (1.0 + i.fatigue.clamp(0.0, 1.0));
            ((rise + d / k::PIN_RUSH_MPS.v()) / k::PIN_T0_S.v()).clamp(k::PIN_COVER_GMIN.v(), 1.0)
        }
        _ => 1.0,
    };
    let g_task = 1.0 / (1.0 + k::PIN_TASK_K.v() * i.urgency.clamp(0.0, 1.0));
    let g_comrades = 1.0 / (1.0 + k::PIN_COMRADES_K.v() * i.comrades_moving.clamp(0.0, 1.0));
    let g_fatigue = 1.0 + k::PIN_FATIGUE_K.v() * i.fatigue.clamp(0.0, 1.0);
    let g_stress = 1.0 + k::PIN_STRESS_K.v() * i.stress.clamp(0.0, 1.0);
    (g_aim * g_cover * g_task * g_comrades * g_fatigue * g_stress).clamp(k::PIN_G_MIN.v(), k::PIN_G_MAX.v())
}

/// The Pinned test both models share: on above `on`, held above `off` by a man already down
/// (pinned or shaken), on the effective suppression (S in the coarse model, g S in the fine one).
pub fn pinned(s_eff: f64, held: bool, on: f64, off: f64) -> bool { s_eff > on || (held && s_eff > off) }

/// What he does about the fire, given whether he is pinned and whether rounds still come near him.
pub fn choose(pinned: bool, under_fire: bool, i: &Inputs) -> PinChoice {
    if pinned {
        return match i.cover_m { Some(d) if !i.in_cover && d <= k::PIN_CRAWL_M.v() => PinChoice::Crawl, _ => PinChoice::StayDown };
    }
    if !under_fire { return PinChoice::Go }
    if i.in_cover { return PinChoice::ReturnFire }
    match i.cover_m { Some(d) if d <= k::PIN_RUSH_M.v() => PinChoice::Bound, _ => PinChoice::Go }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_situation_is_the_coarse_model() {
        for s in [0.0, 0.3, 1.5, 4.0] { assert_eq!(factor(&Inputs::reference(s)), 1.0); }
        // and no fire: the aimed share falls back to the reference
        assert_eq!(factor(&Inputs { aimed: 0.0, ..Inputs::reference(0.0) }), 1.0);
    }

    #[test]
    fn factors_point_the_right_way_and_stay_bounded() {
        let r = Inputs::reference(2.0);
        let aimed = Inputs { aimed: 2.0, ..r };
        let area = Inputs { aimed: 0.0, ..r };
        assert!(factor(&aimed) > 1.0 && factor(&area) < 1.0);
        let near_cover = Inputs { cover_m: Some(4.0), ..r };
        assert!(factor(&near_cover) < 1.0, "a dash to cover 4 m off is shorter than a bound");
        let in_cover = Inputs { in_cover: true, cover_m: Some(0.5), ..r };
        assert_eq!(factor(&in_cover), 1.0, "in cover: as the coarse model (Rowland: defenders are suppressed in their positions)");
        assert!(factor(&Inputs { urgency: 1.0, ..r }) < 1.0);
        assert!(factor(&Inputs { comrades_moving: 1.0, ..r }) < 1.0);
        assert!(factor(&Inputs { fatigue: 1.0, ..r }) > 1.0);
        assert!(factor(&Inputs { stress: 1.0, ..r }) > 1.0);
        let worst = Inputs { aimed: 2.0, fatigue: 1.0, stress: 1.0, ..r };
        let best = Inputs { aimed: 0.0, cover_m: Some(0.0), urgency: 1.0, comrades_moving: 1.0, ..r };
        for i in [worst, best] { let g = factor(&i); assert!((k::PIN_G_MIN.v()..=k::PIN_G_MAX.v()).contains(&g), "{g}"); }
    }

    /// Coarse against fine (docs/01 §13a): one man's suppression under the same fire, run with
    /// the coarse threshold and with the appraisal in a spread of situations. In the reference
    /// situation the two pin and release at the same steps; elsewhere the fine model pins no
    /// sooner than a coarse man with the threshold divided by PIN_G_MAX and no later than one
    /// with it divided by PIN_G_MIN, and releases within SUPP_TAU_S ln(g) of the coarse release
    /// once the fire stops.
    #[test]
    fn coarse_and_fine_agree_in_the_reference_and_stay_within_bounds() {
        let (dt, tau) = (0.5, k::SUPP_TAU_S.v());
        let (on, off) = (k::PIN_ON.v(), k::PIN_OFF.v());
        let w = crate::integrate::near_miss_weight(3.0, true);
        // 20 s of fire, one round every step at 3 m, then quiet: (state per step, suppression)
        let run = |g: f64| {
            let (mut s, mut p) = (0.0f64, false);
            (0..200).map(|i| {
                s = s * (-dt / tau).exp() + if i < 40 { w } else { 0.0 };
                p = pinned(g * s, p, on, off);
                (p, s)
            }).collect::<Vec<_>>()
        };
        let coarse = run(1.0);
        let reference = run(factor(&Inputs::reference(1.0)));
        assert_eq!(coarse, reference, "the reference situation is the coarse model");
        let on_at = |r: &[(bool, f64)]| r.iter().position(|x| x.0);
        let off_at = |r: &[(bool, f64)]| r.iter().rposition(|x| x.0).map(|i| i + 1);
        let (c_on, c_off) = (on_at(&coarse).unwrap(), off_at(&coarse).unwrap());
        let situations = [
            Inputs { aimed: 0.0, ..Inputs::reference(1.0) },
            Inputs { aimed: 1.0, stress: 1.0, fatigue: 1.0, ..Inputs::reference(1.0) },
            Inputs { cover_m: Some(3.0), urgency: 1.0, comrades_moving: 1.0, ..Inputs::reference(1.0) },
            Inputs { in_cover: true, stress: 0.5, ..Inputs::reference(1.0) },
        ];
        for i in situations {
            let g = factor(&i);
            let fine = run(g);
            if let Some(f_on) = on_at(&fine) {
                assert!(f_on + 1 >= on_at(&run(k::PIN_G_MAX.v())).unwrap(), "{i:?}");
                let f_off = off_at(&fine).unwrap();
                let bound = (tau * g.ln().abs() / dt).ceil() as usize + 1;
                assert!((f_off as i64 - c_off as i64).unsigned_abs() as usize <= bound, "{i:?}: released at step {f_off}, coarse {c_off}, bound {bound}");
                if g >= 1.0 { assert!(f_on <= c_on && f_off >= c_off, "{i:?}"); } else { assert!(f_on >= c_on && f_off <= c_off, "{i:?}"); }
            } else {
                assert!(g < 1.0, "{i:?}: only a man who appraises the fire as less dangerous stays up");
            }
        }
        // no fire, no pin, whatever the situation
        for g in [k::PIN_G_MIN.v(), 1.0, k::PIN_G_MAX.v()] { assert!(!pinned(g * 0.0, false, on, off)); }
    }

    #[test]
    fn choices() {
        let r = Inputs::reference(2.0);
        assert_eq!(choose(true, true, &r), PinChoice::StayDown);
        assert_eq!(choose(true, true, &Inputs { cover_m: Some(6.0), ..r }), PinChoice::Crawl);
        assert_eq!(choose(false, true, &Inputs { in_cover: true, ..r }), PinChoice::ReturnFire);
        assert_eq!(choose(false, true, &Inputs { cover_m: Some(12.0), ..r }), PinChoice::Bound);
        assert_eq!(choose(false, true, &r), PinChoice::Go);
        assert_eq!(choose(false, false, &r), PinChoice::Go);
        for c in [PinChoice::StayDown, PinChoice::Crawl] { assert!(c.pinned()); }
        for c in [PinChoice::ReturnFire, PinChoice::Bound, PinChoice::Go] { assert!(!c.pinned()); }
    }
}
