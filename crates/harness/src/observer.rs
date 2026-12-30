//! Look at a controller's requests before the kernel arbitrates them.
//! A recorder must forward even the optional views of the wrapped
//! controller. Otherwise observing a person can change his replay.
use rb_core::control::{Act, AimPoint, Controller, Observation};

pub(crate) fn observe(
    controller: Box<dyn Controller>,
    visit: impl FnMut(&Observation, &dyn Controller, &[Act]) + Send + 'static,
) -> Box<dyn Controller> {
    Box::new(Recorder(controller, visit))
}

struct Recorder<F>(Box<dyn Controller>, F);
impl<F: FnMut(&Observation, &dyn Controller, &[Act]) + Send> Controller for Recorder<F> {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let acts = self.0.step(obs);
        self.1(obs, self.0.as_ref(), &acts);
        acts
    }

    fn kind(&self) -> &'static str {
        self.0.kind()
    }
    fn reason(&self) -> &str {
        self.0.reason()
    }
    fn active_order(&self) -> Option<u64> {
        self.0.active_order()
    }
    fn vehicle_task(&self) -> Option<(&'static str, Option<AimPoint>)> {
        self.0.vehicle_task()
    }
    fn formation_state(&self) -> Option<&'static str> {
        self.0.formation_state()
    }
}
