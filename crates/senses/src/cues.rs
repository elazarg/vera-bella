//! Person cues: what can be made out of a seen man, and at what detail level (docs/04 §2.1).
//!
//! A cue is read if the range is within the cue's range for the observer's attention (attended
//! vs peripheral, interpolated), scaled by light and smoke, and the man has been in view long
//! enough for its level (L2, L3 dwell; doubled peripherally). The reported level is the highest
//! level of any cue read. A few comparisons per pair: no allocation, no sight lines.
use crate::params as k;
use crate::Tgt;
use rb_core::data::{Param, WeaponClass};
use rb_core::person::Posture;
use rb_core::ports::{Activity, Detail, Display, FireCue, Gait, MotionCue, PersonCues, RelDir};
use rb_core::V2;

/// How well the observer sees this man now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// Attended fraction, 0 (peripheral) .. 1 (in the watched sector or tracked).
    pub att: f64,
    /// Range multiplier for contrast cues (light x smoke transmittance).
    pub scale: f64,
    /// Range multiplier for bright point cues (muzzle flash, tracer): light x sqrt(smoke).
    pub flash: f64,
    /// Seconds he has been continuously in view.
    pub dwell: f64,
}

#[inline]
fn lim(att: Param, per: Param, f: f64) -> f64 { per.v() + (att.v() - per.v()) * f }

/// Attended fraction from the attention factor on this bearing (sector factor times the
/// observer's attention base): ATT_OUT_SECTOR maps to 0, ATT_IN_SECTOR to 1.
#[inline]
pub(crate) fn attended(a: f64) -> f64 {
    let (lo, hi) = (k::ATT_OUT_SECTOR.v(), k::ATT_IN_SECTOR.v());
    ((a - lo) / (hi - lo)).clamp(0.0, 1.0)
}

/// Read the cues of `tgt` at range `r`. `toward`: unit vector of the "Toward" direction for the
/// motion cue. `aim_err`: draws a bearing error (1 sd = 1) when a fire bearing is read.
#[inline]
pub(crate) fn read(tgt: &Tgt, r: f64, v: &View, toward: V2, aim_err: impl FnOnce() -> f64) -> PersonCues {
    let f = v.att;
    let rs = r / v.scale.max(1e-9);
    let mut c = PersonCues::default();
    if rs > k::CUE_POSTURE_M.v() && r / v.flash.max(1e-9) > k::CUE_FIRE_MG_M.v() { return c }
    let dwell_k = 2.0 - f;
    let l2 = v.dwell >= k::DWELL_L2_S.v() * dwell_k;
    let l3 = v.dwell >= k::DWELL_L3_S.v() * dwell_k;
    let mut level = Detail::L0;
    if rs <= lim(k::CUE_POSTURE_M, k::CUE_POSTURE_PERIPH_M, f) {
        c.posture = Some(tgt.posture);
        // A man on a horse is seen to be one as soon as his posture is (docs/22).
        c.mounted = tgt.mounted;
        level = Detail::L1;
    }
    if tgt.down { c.level = level; return c }
    // Idle man (still, not firing, nothing in hand to read): posture, stillness, facing.
    if tgt.idle {
        if level == Detail::L1 { c.motion = Some(MotionCue { gait: Gait::Still, dir: RelDir::None }); }
        if l3 && rs <= lim(k::CUE_FACING_M, k::CUE_FACING_PERIPH_M, f) { c.facing = Some(tgt.facing); level = Detail::L3; }
        c.level = level;
        return c;
    }
    let (gl, gp) = match tgt.gait {
        Gait::Rush => (k::CUE_RUSH_M, k::CUE_RUSH_PERIPH_M),
        Gait::Crawl => (k::CUE_CRAWL_M, k::CUE_CRAWL_PERIPH_M),
        // A still man is seen to be still as far as his posture is read.
        Gait::Still => (k::CUE_POSTURE_M, k::CUE_POSTURE_PERIPH_M),
        Gait::Walk => (k::CUE_WALK_M, k::CUE_WALK_PERIPH_M),
    };
    if rs <= lim(gl, gp, f) {
        let dir = if tgt.gait == Gait::Still || toward == V2::ZERO { RelDir::None } else {
            let cs = tgt.vdir.dot(toward);
            let th = k::MOTION_DIR_COS.v();
            if cs >= th { RelDir::Toward } else if cs <= -th { RelDir::Rearward } else { RelDir::Lateral }
        };
        c.motion = Some(MotionCue { gait: tgt.gait, dir });
        level = level.max(Detail::L1);
    }
    let fine = l3 && rs <= lim(k::CUE_FACING_M, k::CUE_FACING_PERIPH_M, f);
    if fine {
        c.facing = Some(tgt.facing);
        level = Detail::L3;
    }
    if l2 && tgt.firing {
        let mg = matches!(tgt.wclass, Some(WeaponClass::Lmg | WeaponClass::Gpmg));
        let fl = if mg { k::CUE_FIRE_MG_M } else { k::CUE_FIRE_SMALL_M };
        if r / v.flash.max(1e-9) <= lim(fl, k::CUE_FIRE_PERIPH_M, f) {
            let class = crate::sight_class(tgt, r);
            let bearing = if fine || tgt.tracer {
                let sd = if tgt.tracer { k::FIRE_BEARING_SD_TRACER.v() } else { k::FIRE_BEARING_SD_AIM.v() };
                Some((tgt.aim_pt - tgt.pos).angle() + aim_err() * sd)
            } else { None };
            c.firing = Some(FireCue { class, rate: tgt.rate, bearing });
            level = level.max(if bearing.is_some() && fine { Detail::L3 } else { Detail::L2 });
        }
    }
    if l2 {
        let act = match tgt.activity {
            Activity::Throwing if rs <= lim(k::CUE_THROW_M, k::CUE_THROW_PERIPH_M, f) => Some(Detail::L2),
            Activity::Reloading | Activity::ClearingStoppage if l3 && rs <= k::CUE_WEAPON_STATE_M.v() * f => Some(Detail::L3),
            Activity::Treating | Activity::CarryingCasualty if rs <= lim(k::CUE_CASUALTY_M, k::CUE_CASUALTY_PERIPH_M, f) => Some(Detail::L2),
            _ => None,
        };
        if let Some(l) = act { c.activity = tgt.activity; level = level.max(l); }
        if tgt.display != Display::None && rs <= lim(k::CUE_DISPLAY_M, k::CUE_DISPLAY_PERIPH_M, f) {
            c.display = tgt.display;
            level = level.max(Detail::L2);
        }
        if tgt.unarmed && rs <= lim(k::CUE_CASUALTY_M, k::CUE_CASUALTY_PERIPH_M, f) {
            c.unarmed = true;
            level = level.max(Detail::L2);
        }
    }
    c.level = level;
    c
}

/// Gait from a moving man's pace (a jog reads as a walk).
#[inline]
pub(crate) fn gait(moving: bool, pace: rb_core::person::Pace) -> Gait {
    use rb_core::person::Pace;
    if !moving { return Gait::Still }
    match pace { Pace::Crawl => Gait::Crawl, Pace::Walk | Pace::Quick => Gait::Walk, Pace::Rush => Gait::Rush }
}

/// Nerve display: a routed man on the move flees; a pinned, shaken, falling-back or routed man
/// who is lying down and not firing cowers (a man falling back on the move shows only his gait
/// and direction: rearward at a run is read as flight by the situation estimate).
#[inline]
pub(crate) fn display(p: &rb_core::person::Person, firing: bool) -> Display {
    use rb_core::person::NerveState::*;
    match p.nerve.state {
        Broken if p.moving() => Display::Fleeing,
        Pinned | Shaken | FallingBack | Broken if !firing && p.posture == Posture::Prone || p.nerve.state == Broken => Display::Cowering,
        _ => Display::None,
    }
}

/// Standard normal from a uniform pair (Box-Muller).
#[inline]
pub(crate) fn normal(u1: f64, u2: f64) -> f64 {
    (-2.0 * u1.max(1e-300).ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}
