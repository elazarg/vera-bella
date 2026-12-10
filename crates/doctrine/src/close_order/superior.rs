//! An officer over formed bodies (docs/22 §6): a general or his aide with battalions under him
//! (his own unit has no men of the ranks, nor have the units directly under him: their staffs).
//! He does not dress or fight a body by the drill; he gives the words of his orders
//! (`Task::Word`, authored in the scenario as his order, e.g. the Prince of Orange's to the 69th
//! at Quatre Bras: "form line") by voice to the units under him, once each when the order's
//! trigger is met. Their commanding officers hear them as their superior's words and act on
//! them as on any word of command (`Formed::hear`, the relay in `Formed::command`).
//!
//! Nothing here runs in a scenario without such an officer.
use super::Formed;
use rb_core::c2::{Addressee, Channel, Content, Task};
use rb_core::control::{Act, Observation};
use rb_core::org::Billet;
use rb_core::person::Posture;

impl Formed {
    /// Is he an officer over battalions?
    pub(super) fn is_superior(obs: &Observation) -> bool {
        let b = obs.billet;
        !b.subordinates.is_empty() && b.member_roles.iter().all(|x| x.1 != Billet::Rifleman)
            && b.subordinate_roles.iter().all(|(_, r)| !r.contains(&Billet::Rifleman))
    }

    /// The code of a word of command by its name (rb-data `CLOSE_ORDER_WORDS`) in his drill.
    fn word_code(&self, word: &str) -> Option<u8> {
        let co = self.doc.close_order.as_ref()?;
        match word {
            "halt" => Some(co.words.halt),
            "forward" => Some(co.words.forward),
            "form" => Some(co.words.form),
            "line" => co.square.as_ref().map(|d| d.line),
            "square" => co.square.as_ref().map(|d| d.square),
            _ => None,
        }
    }

    /// His step: the next word of his orders not yet given, to each unit under him in turn.
    pub(super) fn superior_step(&mut self, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let mut acts = vec![];
        self.reason = "superior: watches";
        if me.posture != Posture::Standing { acts.push(Act::Posture(Posture::Standing)); }
        if !obs.billet.is_leader || me.speaking_until.is_some_and(|u| u > obs.t) { return acts }
        for o in &obs.belief.orders {
            let Task::Word { word } = o.task else { continue };
            if o.to != obs.billet.unit || !crate::util::trigger_met(o, obs, &[]) { continue }
            let Some(code) = self.word_code(word) else { continue };
            // One unit at a time: (order id, unit index) packed in `given`.
            for (k, (u, _)) in obs.billet.subordinates.iter().enumerate() {
                let key = o.id.wrapping_mul(1024).wrapping_add(k as u64);
                if self.given.contains(&key) { continue }
                self.given.push(key);
                acts.push(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(*u), content: Content::Code(code) });
                self.reason = "superior: gives the word of his order";
                return acts;
            }
        }
        acts
    }
}
