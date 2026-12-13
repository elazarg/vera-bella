//! Ammunition passed from man to man (docs/53 §2): `Act::TakeRounds`, `Act::GiveRounds`. Inert unless a
//! controller asks for it (rb-doctrine `supply`, only with a pack's `[doctrine.<id>.supply]`).
//!
//! A man takes rounds for the weapon in his hand from a man within reach: from a casualty (dead,
//! unconscious, unable to walk, or out of the fight) all the rounds of a weapon that fires the
//! same round; from an able comrade, a carrier or a reserve held by a man, spare rounds only and
//! no more than levels the two (half the difference). "In the firing line the ammunition of the
//! dead and wounded should be secured whenever practicable" (IDR 1911 ¶550, docs/42 §25, A);
//! "their boxes were replenished from those of their killed or wounded comrades" (OR 27/1
//! p. 249, A). An enemy casualty's rounds are taken as a friend's (OR 27/1 p. 603: "whether
//! friends or foes", A), an able enemy's never. He is busy `s` seconds (the controller's
//! `take_s`), then loads (`Busy::Reloading`). The mass moves with the rounds.
use super::Sim;
use rb_core::data::{WeaponClass, WeaponType};
use rb_core::events::Event;
use rb_core::person::Busy;
use rb_core::PersonId;

/// Reach for passing rounds, m (as for first aid: `Act::Treat`'s 2.5 m; grade D).
pub const TAKE_REACH_M: f64 = 2.5;

/// Do two weapons fire the same round? The same weapon type, or two small arms whose bullets
/// weigh the same and leave at speeds within 10 % (a rifle and the light or medium MG of its
/// army: .30-06 in the M1, the BAR and the M1919; 7.92 mm in the K98k and the MG 42; a barrel's
/// length changes the speed, not the round). Different calibres cannot be shared (the KGL
/// rifles at La Haye Sainte could not use musket rounds: docs/42 §25, A). Grade D for the rule
/// (no calibre key in the weapon table: docs/12 §7).
pub fn same_round(a: &WeaponType, b: &WeaponType) -> bool {
    if a.name == b.name { return true }
    let small = |c: WeaponClass| !matches!(c, WeaponClass::Grenade | WeaponClass::AntiTank | WeaponClass::Cannon);
    small(a.class) && small(b.class)
        && (a.bullet_kg.v() - b.bullet_kg.v()).abs() <= 1e-6 * a.bullet_kg.v().max(1e-9)
        && (a.muzzle_v.v() - b.muzzle_v.v()).abs() <= 0.1 * a.muzzle_v.v()
}

impl Sim {
    /// `Act::TakeRounds` (see the module).
    pub(super) fn take_rounds(&mut self, who: PersonId, from: PersonId, n: u32, s: f64) {
        if !self.free(who) { return self.refuse(who, "busy") }
        if from == who || from.0 as usize >= self.w.persons.len() { return self.refuse(who, "nothing to take") }
        let p = self.w.person(who);
        let d = self.w.person(from);
        let Some(ws) = p.kit.weapon.as_ref() else { return self.refuse(who, "no weapon") };
        if d.pos.dist(p.pos) > TAKE_REACH_M { return self.refuse(who, "not within reach") }
        let casualty = d.is_casualty();
        if d.side != p.side && !casualty { return self.refuse(who, "nothing to take") }
        let wt = self.w.catalogue.weapon(ws.ty);
        let have = ws.loaded + ws.spare;
        // the donor's weapon that fires the taker's round: in hand first, then slung
        let slot = [d.kit.weapon.as_ref(), d.kit.second.as_ref()].iter().position(|x| x.is_some_and(|dw| same_round(wt, self.w.catalogue.weapon(dw.ty))));
        let Some(slot) = slot else { return self.refuse(who, "nothing to take") };
        let dw = if slot == 0 { d.kit.weapon.as_ref() } else { d.kit.second.as_ref() }.expect("slot");
        let avail = if casualty { dw.loaded + dw.spare } else { dw.spare.min((dw.loaded + dw.spare).saturating_sub(have) / 2) };
        let k = avail.min(n);
        if k == 0 { return self.refuse(who, "nothing to take") }
        let kg_d = self.w.catalogue.weapon(dw.ty).cartridge_kg.v();
        let kg_t = wt.cartridge_kg.v();
        let t = self.w.t;
        {
            let dm = self.w.person_mut(from);
            let dw = if slot == 0 { dm.kit.weapon.as_mut() } else { dm.kit.second.as_mut() }.expect("slot");
            let a = k.min(dw.spare);
            dw.spare -= a;
            dw.loaded -= k - a;
            dm.kit.carried_kg = (dm.kit.carried_kg - k as f64 * kg_d).max(0.0);
        }
        let pm = self.w.person_mut(who);
        if let Some(ws) = pm.kit.weapon.as_mut() { ws.spare += k; }
        pm.kit.carried_kg += k as f64 * kg_t;
        pm.busy = Busy::Reloading { until: t + s.max(0.0) };
        self.w.log.push(Event::Note { t, who: Some(who), text: format!("resupplied: {k} rounds from #{}", from.0) });
    }

    /// `Act::GiveRounds`: a carrier hands up to `n` of his spare rounds to `to` within reach, for
    /// the weapon in `to`'s hand, if his own (in hand or slung) fires the same round. The giver
    /// is busy `s`; the receiver is not stopped (he loads when he next reloads).
    pub(super) fn give_rounds(&mut self, who: PersonId, to: PersonId, n: u32, s: f64) {
        if !self.free(who) { return self.refuse(who, "busy") }
        if to == who || to.0 as usize >= self.w.persons.len() { return self.refuse(who, "nobody to give to") }
        let p = self.w.person(who);
        let r = self.w.person(to);
        if r.side != p.side || r.body.dead { return self.refuse(who, "nobody to give to") }
        if r.pos.dist(p.pos) > TAKE_REACH_M { return self.refuse(who, "not within reach") }
        let Some(rw) = r.kit.weapon.as_ref() else { return self.refuse(who, "nobody to give to") };
        let rt = self.w.catalogue.weapon(rw.ty);
        let slot = [p.kit.weapon.as_ref(), p.kit.second.as_ref()].iter().position(|x| x.is_some_and(|gw| same_round(rt, self.w.catalogue.weapon(gw.ty))));
        let Some(slot) = slot else { return self.refuse(who, "nothing to give") };
        let gw = if slot == 0 { p.kit.weapon.as_ref() } else { p.kit.second.as_ref() }.expect("slot");
        let k = gw.spare.min(n);
        if k == 0 { return self.refuse(who, "nothing to give") }
        let kg_g = self.w.catalogue.weapon(gw.ty).cartridge_kg.v();
        let kg_r = rt.cartridge_kg.v();
        let t = self.w.t;
        {
            let gm = self.w.person_mut(who);
            let gw = if slot == 0 { gm.kit.weapon.as_mut() } else { gm.kit.second.as_mut() }.expect("slot");
            gw.spare -= k;
            gm.kit.carried_kg = (gm.kit.carried_kg - k as f64 * kg_g).max(0.0);
            gm.busy = Busy::Reloading { until: t + s.max(0.0) };
        }
        let rm = self.w.person_mut(to);
        if let Some(ws) = rm.kit.weapon.as_mut() { ws.spare += k; }
        rm.kit.carried_kg += k as f64 * kg_r;
        self.w.log.push(Event::Note { t, who: Some(to), text: format!("resupplied: {k} rounds from #{}", who.0) });
    }
}
