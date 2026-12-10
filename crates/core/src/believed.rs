//! Believed maps (docs/09 D9, P3: truth is private). With `TerrainRules::believed_maps`, a
//! controller reads the map as its man believes it: the true map minus the changes (walls built
//! or breached, holes dug, wire cut) he has not perceived. A man learns a change by being near
//! where it happened (`LEARN_NEAR_M`, heard and felt), or by having it in clear view within
//! `LEARN_SEE_M`. He is credited with changes in order: he knows the map as of the first change
//! he has not perceived (`Terrain::as_known`), which errs toward an older map, never a newer one.
//!
//! Inert until something changes the map: with no logged change every man reads the truth and
//! no copy of the map is made. One copy is kept per stale state in use, shared by every man who
//! believes it.
use crate::geom::V2;
use crate::person::Person;
use crate::terrain::Terrain;

/// A change within this distance is perceived regardless of sight (heard, felt), m. Grade T.
pub const LEARN_NEAR_M: f64 = 15.0;
/// A change in clear view within this distance is perceived, m (a new gap or wall is plain at
/// a couple of hundred metres by day; grade T).
pub const LEARN_SEE_M: f64 = 200.0;
/// Least transmittance of a clear view (hedges and vegetation in between), 0..1. Grade T.
const LEARN_TRANSMITTANCE: f64 = 0.3;

#[derive(Clone, Debug, Default)]
pub struct BelievedMaps {
    /// Per person: how many logged changes he knows (a prefix of `Terrain::changes`).
    known: Vec<usize>,
    /// The believed maps in use: (number of changes known, the map then).
    maps: Vec<(usize, Terrain)>,
}

impl BelievedMaps {
    /// Bring each man's knowledge up to date with what he can perceive now, and keep a map for
    /// every state of knowledge in use. Cheap when nothing changed (one comparison per man).
    pub fn update(&mut self, truth: &Terrain, persons: &[Person]) {
        let n_changes = truth.changes.len();
        self.known.resize(persons.len(), 0);
        if n_changes == 0 { self.maps.clear(); return }
        for (i, p) in persons.iter().enumerate() {
            if !p.can_act() { continue }
            while self.known[i] < n_changes && perceives(truth, p, truth.changes[self.known[i]].at) { self.known[i] += 1; }
        }
        let known = &self.known;
        self.maps.retain(|(k, _)| known.contains(k));
        for i in 0..self.known.len() {
            let k = self.known[i];
            if k < n_changes && !self.maps.iter().any(|(m, _)| *m == k) {
                if let Some(t) = truth.as_known(k) { self.maps.push((k, t)); }
            }
        }
    }
    /// The map man `i` believes: the truth if he knows every change.
    pub fn map_for<'a>(&'a self, i: usize, truth: &'a Terrain) -> &'a Terrain {
        match self.known.get(i) {
            Some(&k) if k < truth.changes.len() => self.maps.iter().find(|(m, _)| *m == k).map_or(truth, |(_, t)| t),
            _ => truth,
        }
    }
    /// Man `i` is told what another knows of the map ("the gap is here", docs/20 §4): he is
    /// credited with the first `k` logged changes if he knew fewer (a map known in order).
    pub fn credit(&mut self, i: usize, k: usize) {
        if self.known.len() <= i { self.known.resize(i + 1, 0); }
        if self.known[i] < k { self.known[i] = k; }
    }
    /// How many logged changes man `i` knows.
    pub fn known(&self, i: usize) -> usize { self.known.get(i).copied().unwrap_or(0) }
}

fn perceives(t: &Terrain, p: &Person, at: V2) -> bool {
    let d = p.pos.dist(at);
    if d <= LEARN_NEAR_M { return true }
    if d > LEARN_SEE_M { return false }
    let s = t.sight(p.eye(t.ground(p.pos)), at.with_z(t.ground(at) + 0.5));
    !s.blocked && s.transmittance >= LEARN_TRANSMITTANCE
}
