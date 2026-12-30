//! The replay JSON for the viewers (render/SCHEMA.md): `rb replay`, `rb gallery`.
use super::{era_meta::era_meta, options_json};
use crate::opts::{experiment, scenario, Opts};
use crate::BUILD_ID;
use rb_core::events::Event;
use rb_sim::stats::Outcome;
use std::collections::BTreeMap;

/// Stream a raster without allocating an i64 per grid node in the browser.
fn write_runs(s: &mut String, mut values: impl Iterator<Item = i64>) {
    use std::fmt::Write as _;
    let Some(mut previous) = values.next() else { return };
    let mut count = 1usize;
    for value in values {
        if value == previous {
            count += 1;
        } else {
            write!(s, "{previous},{count},").unwrap();
            previous = value;
            count = 1;
        }
    }
    write!(s, "{previous},{count}").unwrap();
}

/// The palette is one-based. Export the final cell values after all patches
/// (including water) have been applied. Never infer a way from bare ground.
fn append_ways(s: &mut String, t: &rb_core::terrain::Terrain) {
    use rb_core::terrain::Way;
    if !t.goings.iter().any(|g| g.way != Way::None) { return }
    let mut codes = [0i64; 256];
    for (i, g) in t.goings.iter().enumerate() {
        codes[i+1] = match g.way { Way::None => 0, Way::Track => 1, Way::Road => 2 };
    }
    let way = |&i: &u8| codes[i as usize];
    if !t.going.iter().map(way).any(|v| v != 0) { return }
    s.push_str(",\"way\":[");
    write_runs(s, t.going.iter().map(way));
    s.push(']');
}

/// Static portion of the viewer document through the persons array, without the closing brace.
pub fn scene_header(o: &Opts, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim) -> String {
    use std::fmt::Write as _;
    let sc = &e.sc;
    let esc = super::json_esc;
    let mut s = String::new();
    write!(s, "{{\"schema_version\":3,").unwrap();
    let t = &sim.w.terrain;
    write!(s, "\"terrain\":{{\"w\":{},\"h\":{},\"cell\":{},\"nx\":{},\"ny\":{},", t.width_m(), t.depth_m(), t.cell_m, t.nx, t.ny).unwrap();
    // Downsample rasters ×2 for size.
    let (sx, sy) = ((t.nx + 1) / 2, (t.ny + 1) / 2);
    write!(s, "\"sx\":{sx},\"sy\":{sy},\"height\":[").unwrap();
    // (keyed and --no-legacy: the v1 rasters are empty, as the v1 frames: terrain2 has them whole)
    let v1 = !(o.thin > 0.0 && o.no_legacy);
    if v1 { for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.1},", t.height_m[k]).unwrap(); } } s.pop(); }
    s.push_str("],\"veg\":[");
    if v1 { for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.2},", t.veg_extinction[k] * (t.veg_height_m[k] > 0.0) as i32 as f32).unwrap(); } } s.pop(); }
    // v2: walls carry height and thickness after the v1 fields.
    s.push_str("],\"walls\":[");
    for wl in &t.walls { write!(s, "[{:.1},{:.1},{:.1},{:.1},\"{:?}\",{:.2},{:.2}],", wl.a.x, wl.a.y, wl.b.x, wl.b.y, wl.material, wl.height_m, wl.thickness_m).unwrap(); }
    if !t.walls.is_empty() { s.pop(); }
    s.push_str("]},");
    // v2: full-resolution rasters. Heights in cm, delta-coded in row-major order; vegetation
    // height (dm) and extinction (1/1000 m) run-length coded as [value, run, ...].
    {
        write!(s, "\"terrain2\":{{\"cell\":{},\"nx\":{},\"ny\":{},\"h_cm\":[", t.cell_m, t.nx, t.ny).unwrap();
        let mut prev = 0i64;
        for &h in &t.height_m { let v = (h as f64 * 100.0).round() as i64; write!(s, "{},", v - prev).unwrap(); prev = v; }
        s.pop();
        s.push_str("],\"veg_h_dm\":[");
        write_runs(&mut s, t.veg_height_m.iter().map(|&v| (v as f64 * 10.0).round() as i64));
        s.push_str("],\"veg_k_milli\":[");
        write_runs(&mut s, t.veg_extinction.iter().zip(&t.veg_height_m).map(|(&k, &h)| if h > 0.0 { (k as f64 * 1000.0).round() as i64 } else { 0 }));
        s.push(']');
        append_ways(&mut s, t);
        s.push_str("},");
    }
    // v2 (additive): dug positions (core `Excavation`), see render/SCHEMA.md.
    {
        s.push_str("\"excavations\":[");
        for e in &t.excavations {
            let tr: Vec<String> = e.trace().iter().map(|p| format!("[{:.2},{:.2}]", p.x, p.y)).collect();
            write!(s, "{{\"kind\":\"{:?}\",\"trace\":[{}],\"width_m\":{:.2},\"depth_m\":{:.2},\"stand_depth_m\":{:.2},\"parapet_height_m\":{:.2},\"parapet_width_m\":{:.2},\"fire_step\":{},\"overhead_cover_m\":{:.2}}},",
                e.kind, tr.join(","), e.width_m, e.depth_m, e.stand_depth_m(), e.parapet_height_m, rb_core::terrain::PARAPET_WIDTH_M, e.has_fire_step, e.overhead_cover_m).unwrap();
        }
        if !t.excavations.is_empty() { s.pop(); }
        s.push_str("],");
    }
    // v2 (additive): obstacle belts (core `Obstacle`: wire), written only on maps that have them,
    // with the gaps as at the start of the run. See render/SCHEMA.md.
    if !t.obstacles.is_empty() {
        s.push_str("\"obstacles\":[");
        for o in &t.obstacles {
            let gaps: Vec<String> = o.gaps.iter().map(|g| format!("[{:.2},{:.2}]", g.0, g.1)).collect();
            write!(s, "{{\"a\":[{:.2},{:.2}],\"b\":[{:.2},{:.2}],\"depth_m\":{:.2},\"gaps\":[{}]}},", o.a.x, o.a.y, o.b.x, o.b.y, o.depth_m, gaps.join(",")).unwrap();
        }
        s.pop();
        s.push_str("],");
    }
    // v2 (additive): standing water and bridge decks, written only on maps that have them.
    // `water` is the depth at every grid node of terrain2 in dm, run-length coded as
    // [value, run, ...] (the ground height there is the water's surface). See render/SCHEMA.md.
    if !t.water_m.is_empty() {
        s.push_str("\"water\":{\"depth_dm\":[");
        write_runs(&mut s, t.water_m.iter().map(|&d| (d as f64 * 10.0).round() as i64));
        s.push_str("]},");
    }
    if !t.bridges.is_empty() {
        s.push_str("\"bridges\":[");
        for (a, b, wd) in &t.bridges { write!(s, "{{\"a\":[{:.2},{:.2}],\"b\":[{:.2},{:.2}],\"width_m\":{:.2}}},", a.x, a.y, b.x, b.y, wd).unwrap(); }
        s.pop();
        s.push_str("],");
    }
    {
        let w = &sim.w;
        let sides: Vec<String> = w.sides.iter().map(|x| format!("\"{}\"", esc(&x.name))).collect();
        write!(s, "\"meta\":{{\"scenario\":\"{}\",\"seed\":{},\"dt\":{},\"hz\":{},\"attacker\":{},\"objective\":[{:.1},{:.1}],\"wind\":[{:.2},{:.2}],\"sides\":[{}],\"lod\":{},\"build\":\"{}\",\"pack\":\"{}\",\"pack_hash\":\"{}\",{}",
            esc(sc.name), e.cfg.seed, w.dt, o.hz, sc.attacker.0, sc.objective.x, sc.objective.y, w.wind.x, w.wind.y, sides.join(","), e.lod, esc(BUILD_ID), esc(&rb_sim::pack::current().pack.id), rb_sim::pack::current().pack.hash_hex(), era_meta(w, sc.name)).unwrap();
        // What things look like, from the pack (`super::look`; render/SCHEMA.md `meta.look`).
        s.push_str(&super::look::meta_look());
        if sc.status == rb_sim::scenario::Status::Wip {
            write!(s, "\"status\":\"wip\",\"title\":{},\"subtitle\":{},",
                super::json_str(sc.title), super::json_str(sc.subtitle)).unwrap();
            if let Some(biome) = sc.biome {
                write!(s, "\"biome\":{},", super::json_str(biome)).unwrap();
            }
        }
        if o.thin > 0.0 {
            write!(s, "\"track_err_m\":{},", super::tracks::TRACK_ERR_M).unwrap();
            // V5: the other bounds of a keyed file (render/SCHEMA.md "Keyed tracks").
            write!(s, "\"sup_err\":{},\"near_per_man\":\"sample\",\"dust_err\":{{\"rel\":{},\"depth\":{}}},", super::tracks::SUP_ERR, super::tracks::DUST_REL, super::tracks::DUST_DEPTH).unwrap();
        }
        write!(s, "\"options\":{}}},", options_json(o, &e, false)).unwrap();
    }
    s.push_str("\"units\":[");
    for u in &sim.w.units {
        let parent = u.parent.map(|p| p.0 as i64).unwrap_or(-1);
        // `formation` only for a skirmish screen (docs/07 §11.8; additive).
        let fm = if u.formation == rb_core::org::Formation::Skirmish { ",\"formation\":\"skirmish\"" } else { "" };
        // `army`: the pack's army id (additive, V5): what `meta.look.army` is keyed by.
        let army = super::look::army_of(u);
        let army = if army.is_empty() { String::new() } else { format!(",\"army\":{}", super::json_str(army)) };
        write!(s, "{{\"name\":\"{}\",\"side\":{},\"echelon\":\"{:?}\",\"parent\":{},\"members\":[{}]{}{army}}},", esc(&u.name), u.side.0, u.echelon, parent,
            u.members.iter().map(|m| m.0.to_string()).collect::<Vec<_>>().join(","), fm).unwrap();
    }
    s.pop(); s.push_str("],\"persons\":[");
    for p in &sim.w.persons {
        let (wn, wc) = match &p.kit.weapon { Some(ws) => { let ty = sim.w.catalogue.weapon(ws.ty); (ty.name, format!("{:?}", ty.class)) } None => ("", "None".into()) };
        write!(s, "{{\"name\":\"{}\",\"side\":{},\"unit\":{},\"billet\":\"{:?}\",\"weapon\":\"{}\",\"wclass\":\"{}\",\"leader\":{}}},",
            esc(&p.name), p.side.0, p.unit.0, p.billet, esc(wn), esc(&wc), p.billet.is_leader()).unwrap();
    }
    s.pop(); s.push(']');
    s
}

/// An absolute schema v2 observation. File exports delta-code these before writing.
pub fn person_record(w: &rb_core::World, p: &rb_core::person::Person) -> [i64; 5] {
    use rb_core::person::{Busy, Pace, Posture};
    let st = if p.body.dead { 3 } else if p.is_casualty() { 2 } else if p.body.is_wounded() { 1 } else { 0 };
    let nv = p.nerve.state.code() as i64;
    let po = match p.posture { Posture::Standing => 0, Posture::Kneeling => 1, Posture::Prone => 2 };
    // A slow self-propelled crawl can fall below the 0.2 m/s
    // activity threshold. Preserve it for replay interpolation.
    let crawling = p.pace == Pace::Crawl && p.move_to.is_some() && p.vel.len() > 1e-6;
    let mv = if !p.moving() && !crawling { 0 } else { match p.pace { Pace::Crawl => 1, Pace::Walk => 2, Pace::Quick => 3, Pace::Rush => 4 } };
    let lod = (w.unit(p.unit).fidelity == rb_core::org::Fidelity::Element) as i64;
    let busy = match p.busy { Busy::Free => 0, Busy::Reloading { .. } => 1, Busy::ClearingStoppage { .. } => 2, Busy::Speaking { .. } => 3, Busy::Throwing { .. } => 4, Busy::Treating { .. } => 5, Busy::ChangingPosture { .. } => 6 };
    let sup = (p.nerve.suppression * 4.0).round().clamp(0.0, 15.0) as i64;
    // nerve: codes 0-3 in bits 4-5, code 4 (falling back) as bit 22 over them (render/SCHEMA.md)
    let packed = po | st << 2 | (nv & 3) << 4 | mv << 6 | lod << 9 | busy << 10 | sup << 13 | (p.out_of_action as i64) << 17 | (p.kit.grenades.min(15) as i64) << 18 | (nv >> 2) << 22;
    let fq = ((p.facing / std::f64::consts::TAU * 64.0).round() as i64).rem_euclid(64);
    let ammo = p.kit.weapon.as_ref().map(|ws| (ws.loaded + ws.spare) as i64).unwrap_or(0);
    [(p.pos.x * 10.0).round() as i64, (p.pos.y * 10.0).round() as i64, fq, packed, ammo]
}

/// The same per-sample visual effects for live and recorded observations.
#[derive(Default, Clone)]
pub struct ViewerEffects {
    s2: Vec<String>, h2: Vec<String>, n2: Vec<String>,
    g2: Vec<String>, b2: Vec<String>, w2: Vec<String>,
}

impl ViewerEffects {
    fn is_empty(&self) -> bool {
        let Self { s2, h2, n2, g2, b2, w2 } = self;
        [s2, h2, n2, g2, b2, w2].iter().all(|v| v.is_empty())
    }

    pub fn append_sample(events: &[Event], rest: &mut String) {
        let mut effects = Self::default();
        for e in events { effects.push(e, None); }
        effects.flush(rest, false);
    }

    fn push(&mut self, e: &Event, near: Option<&mut super::tracks::Near>) {
        let Self { s2, h2, n2, g2, b2, w2 } = self;
        match e {
            Event::Shot { t, shooter, from, aim, rounds } => {
                s2.push(format!("{:.2},{},{:.1},{:.1},{:.1},{:.1},{}", t, shooter.0, from.x, from.y, aim.x, aim.y, rounds));
            }
            Event::Detonation { t, at } => { b2.push(format!("{:.2},{:.1},{:.1}", t, at.x, at.y)); }
            Event::Hit { t, shooter, victim, region, range_m, .. } => h2.push(format!("{:.2},{},{},{},{:.0}", t, shooter.0, victim.0, *region as u8, range_m)),
            // (keyed files: only the near misses the viewer draws)
            // (and the nearest one per man per sample: `super::tracks::Near`)
            Event::NearMiss { t, victim, miss_m, .. } => match near {
                None => n2.push(format!("{:.2},{},{:.1}", t, victim.0, miss_m)),
                Some(n) if *miss_m <= super::tracks::NEAR_DRAWN_M => n.add(*t, victim.0 as usize, *miss_m),
                _ => {}
            },
            Event::Grenade { t, thrower, at } => g2.push(format!("{:.2},{},{:.1},{:.1},0", t, thrower.0, at.x, at.y)),
            Event::Smoke { t, thrower, at } => g2.push(format!("{:.2},{},{:.1},{:.1},1", t, thrower.0, at.x, at.y)),
            Event::Wounded { t, who, region, ais } => w2.push(format!("{:.2},{},{},{}", t, who.0, *region as u8, ais)),
            _ => {}
        }
    }

    fn flush(&mut self, rest: &mut String, keyed: bool) {
        use std::fmt::Write as _;
        let Self { s2, h2, n2, g2, b2, w2 } = self;
        for (key, v) in [("s", s2), ("h", h2), ("n", n2), ("g", g2), ("b", b2), ("w", w2)] {
            if !v.is_empty() {
                let l = v.join(",");
                write!(rest, ",\"{key}\":[{}]", if keyed { super::tracks::compact(&l) } else { l }).unwrap();
                v.clear();
            }
        }
    }
}

/// Re-simulate a run and record frames for the viewers.
///
/// Schema v1 (`frames`, `events`, `terrain.height/veg/walls`) is kept for viewer/index.html.
/// Schema v2 adds `schema_version`, `meta`, `terrain2`, extra trailing fields on walls and
/// persons, `frames2` (quantised change-only person tracks at `--hz`, exact-time effects) and
/// `events2`. render/SCHEMA.md documents both. The export only reads the World.
/// With `--thin S` the person tracks are sampled every S s (instead of every 1/hz s) through
/// quiet stretches; see render/SCHEMA.md, frames2.
pub fn replay(o: &Opts) -> String { replay_run(o).0 }

/// `replay`, also returning the finished simulation and its outcome (for `rb gallery`).
pub fn replay_run(o: &Opts) -> (String, rb_sim::Sim, Outcome) {
    let sc = &scenario(o);
    // (a drill is watched man by man: `Experiment::resolve` turns its Element tier off)
    let e = experiment(o, sc, o.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let mut rec = Recorder::new(o, &e, &sim, sc.name, sc.summary);
    let outcome = loop {
        // one tick and the end check (`Experiment::advance`); the terminal tick is sampled too
        let end = e.advance(&mut sim);
        if let Some(oc) = rec.observe(&sim, end) { break oc }
    };
    (rec.finish(&sim, &format!("{outcome:?}")), sim, outcome)
}

/// A recording in progress: the document's head and everything `replay` gathers tick by tick.
/// `replay_run` makes one at the start of a run and finishes it at the end. A host that shows a
/// run while it is simulated (the browser, `examples/browser.rs`) asks for the document so far
/// (`emit`) as often as it likes, and may begin a new window at the current time (`restart`):
/// the person, vehicle, horse and belief tracks of a window begin at its start (every record
/// written in full there), while the events, messages, order trace, care and vehicle hits are
/// read from the world's whole log each time, so they always cover the run from its beginning.
#[derive(Clone)]
pub struct Recorder {
    o: Opts,
    scenario: String,
    summary: String,
    /// The head (`scene_header`) and the v1 frames.
    s: String,
    /// v3: orders each person holds at the start of the run (briefed before it).
    orders0: Vec<(usize, u64, String)>,
    shots: Vec<String>,
    booms: Vec<String>,
    // v2 accumulators (flushed every v2 sample).
    effects: ViewerEffects,
    // The person records and smoke keys, keyed under --thin (`super::tracks`; render/SCHEMA.md).
    f2: super::tracks::Frames,
    distances: Vec<f64>,
    motion_history: String,
    near: super::tracks::Near,
    last_rec: Vec<Option<[i64; 5]>>,
    smoke_last: BTreeMap<i64, (f64, String)>,
    last_leader: Vec<i64>,
    last_ev: usize,
    first: bool,
    // Thinning (--thin): the last combat event and the time of the last v2 sample written.
    last_combat: f64,
    last_sample: f64,
    recs: Vec<[i64; 5]>,
    // v3 (additive, docs/14): vehicle tracks, one sample a second, only when there are vehicles.
    ptrack: Vec<String>,
    // Vehicle shots (every mount) and per-vehicle state records written when they change
    // (crew by seat, hatches, parts, ammunition, fuel; speed), render/SCHEMA.md `pshots`, `pstat`.
    pshots: Vec<String>,
    pstat: Vec<String>,
    pstat_last: Vec<String>,
    // Each vehicle's task and target as its commander's doctrine gives them (docs/15),
    // written when they change: render/SCHEMA.md `ptask`.
    ptask: Vec<String>,
    ptask_last: Vec<String>,
    // Towed guns (docs/21): mode, trail, pit, the men serving, last round, written when they
    // change: render/SCHEMA.md `pgun`.
    pgun: Vec<String>,
    pgun_last: Vec<String>,
    // Horses (docs/22 §7): a record per horse when its gait, state or rider changes (and where
    // it lies when not under him), and each unit's formation state from its leader's controller
    // (square forming or formed; a squadron's gait, charge, rally) when it changes.
    hstat: Vec<String>,
    hstat_last: Vec<String>,
    uform: Vec<String>,
    uform_last: Vec<&'static str>,
    // What the men believe (render/SCHEMA.md "Beliefs"): `super::belief`.
    bel: super::belief::Beliefs,
}

impl Recorder {
    /// A recording that begins at the simulation's current time (`replay_run`: the start).
    pub fn new(o: &Opts, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim, scenario: &str, summary: &str) -> Recorder {
        let orders0 = sim.w.persons.iter().enumerate().flat_map(|(i, p)| p.belief.orders.iter().map(move |o| (i, o.id, o.task.describe()))).collect();
        Recorder::with_orders(o, e, sim, scenario, summary, orders0)
    }

    fn with_orders(o: &Opts, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim, scenario: &str, summary: &str, orders0: Vec<(usize, u64, String)>) -> Recorder {
        let mut s = scene_header(o, e, sim);
        s.push_str(",\"frames\":[");
        let np = sim.w.persons.len();
        Recorder {
            o: o.clone(), scenario: scenario.into(), summary: summary.into(), s, orders0,
            shots: vec![], booms: vec![], effects: ViewerEffects::default(),
            distances: vec![], motion_history: String::new(), f2: super::tracks::Frames::new(np, o.thin > 0.0), near: super::tracks::Near::new(np),
            last_rec: vec![None; np], smoke_last: BTreeMap::new(), last_leader: vec![-2; sim.w.units.len()],
            // (what the build logged before the first tick belongs to the first sample)
            last_ev: if sim.w.tick == 0 { 0 } else { sim.w.log.events.len() },
            first: true, last_combat: f64::NEG_INFINITY, last_sample: f64::NEG_INFINITY, recs: Vec::with_capacity(np),
            ptrack: vec![], pshots: vec![], pstat: vec![], pstat_last: vec![], ptask: vec![], ptask_last: vec![],
            pgun: vec![], pgun_last: vec![], hstat: vec![], hstat_last: vec![], uform: vec![], uform_last: vec![],
            bel: super::belief::Beliefs::new(&sim.w, o.thin),
        }
    }

    /// Use per-observer strings for people in a large live display. Call
    /// before the first sample. Restarts keep the same representation.
    pub fn index_observers(&mut self) {
        assert!(self.first);
        self.bel.index_people();
    }

    /// A new window at the current time, with the first sample taken now (`start`): the tracks
    /// begin here, the orders of the start of the run are kept for the trace.
    pub fn restart(&self, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim) -> Recorder {
        self.next_window(e,sim,self.bel.clone())
    }

    /// The live host has already sent the old window. Reuse current
    /// marks and their storage without duplicating every observer's map.
    pub fn restart_in_place(&mut self, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim) {
        let bel = std::mem::take(&mut self.bel);
        *self = self.next_window(e,sim,bel);
    }

    fn next_window(&self, e: &rb_sim::experiment::Experiment, sim: &rb_sim::Sim, bel: super::belief::Beliefs) -> Recorder {
        let mut r = Recorder::with_orders(&self.o, e, sim, &self.scenario, &self.summary, self.orders0.clone());
        r.distances = self.f2.end_distances(&self.distances);
        r.motion_history = self.f2.motion_history();
        r.bel = bel;
        r.bel.restart();
        // The visual lifetime of a rut is three minutes. Keep that
        // much vehicle motion for ruts and drifting dust. The new
        // window takes its own sample of the common end point below.
        let end = self.ptrack.len().saturating_sub(1);
        r.ptrack.extend_from_slice(&self.ptrack[end.saturating_sub(180)..end]);
        r.start(sim);
        r
    }

    /// Take a sample now, before any tick of this window: a shown run begins with the scene as
    /// it stands (a file written by `replay` begins with its first due sample instead).
    pub fn start(&mut self, sim: &rb_sim::Sim) { self.step(sim, None, true); }

    /// After each tick (`Experiment::advance`, whose result is `end`): `Some` once the run has
    /// ended and its last sample is taken.
    pub fn observe(&mut self, sim: &rb_sim::Sim, end: Option<Outcome>) -> Option<Outcome> { self.step(sim, end, false) }

    /// Roughly the bytes held so far (a host's cue to begin a new window).
    pub fn held(&self) -> usize {
        let rows = |v: &Vec<String>| v.iter().map(String::len).sum::<usize>();
        self.s.len() + self.bel.held() + self.f2.held() + rows(&self.ptrack) + rows(&self.pshots) + rows(&self.pstat) + rows(&self.ptask) + rows(&self.pgun) + rows(&self.hstat) + rows(&self.uform)
    }

    /// The document as it stands, the recording left as it is. `outcome`: "" while running.
    pub fn emit(&self, sim: &rb_sim::Sim, outcome: &str) -> String {
        // Only the open JSON prefix and the pending frame keys are consumed.
        // The observer tables can be much larger than the document itself.
        self.assemble(self.s.clone(), self.f2.clone(), sim, outcome)
    }

    fn step(&mut self, sim: &rb_sim::Sim, end: Option<Outcome>, start: bool) -> Option<Outcome> {
        use std::fmt::Write as _;
        use rb_core::person::Posture;
        let esc = super::json_esc;
        const QUIET_S: f64 = 10.0;
        let Recorder { o, s, shots, booms, effects, f2, near, last_rec, smoke_last, last_leader, last_ev, first, last_combat, last_sample, recs,
            ptrack, pshots, pstat, pstat_last, ptask, ptask_last, pgun, pgun_last, hstat, hstat_last, uform, uform_last, bel, .. } = self;
        let keyed = f2.keyed();
        let ticks_per_s = rb_sim::experiment::ticks_per_s(sim);
        let hz = o.hz as u64;
        // Collect shot lines and hits every tick from the event log.
        let evs = &sim.w.log.events;
        let mut carry_changed = false;
        for e in &evs[*last_ev..] {
            effects.push(e, keyed.then_some(&mut *near));
            match e {
                Event::Shot { t, shooter, from, aim, rounds } => {
                    shots.push(format!("[{:.1},{},{:.1},{:.1},{:.1},{:.1},{}]", t, shooter.0, from.x, from.y, aim.x, aim.y, rounds));
                }
                Event::Detonation { at, .. } => { booms.push(format!("[{:.1},{:.1}]", at.x, at.y)); }
                Event::CasualtyCarry { .. } => carry_changed = true,
                Event::Incapacitated { who, t } | Event::Died { who, t } | Event::Surrendered { who, t } => bel.stop(&sim.w, *who, *t),
                Event::PlatformShot { t, platform, mount, by, round, from, aim } => {
                    let tg = vtarget(&sim, platform.0 as usize).1.map_or("\"\",-1".to_string(), |x| format!("\"{}\",{}", x.0, x.1));
                    pshots.push(format!("[{:.2},{},{},{},\"{}\",{:.1},{:.1},{:.1},{:.1},{}]", t, platform.0, mount, by.0, esc(round), from.x, from.y, aim.x, aim.y, tg))
                }
                _ => {}
            }
            if matches!(e, Event::Shot { .. } | Event::Detonation { .. } | Event::Hit { .. } | Event::NearMiss { .. } | Event::Grenade { .. } | Event::Smoke { .. } | Event::Wounded { .. }) { *last_combat = sim.w.t; }
        }
        *last_ev = evs.len();
        bel.tick(&sim.w);
        if start || sim.w.tick.saturating_sub(1) % sim.periods.perceive == 0 {
            bel.attention(&sim.w);
        }
        if start || sample_due(sim.w.tick, hz, ticks_per_s) || carry_changed || end.is_some() {
            let w = &sim.w;
            recs.clear();
            for p in &w.persons {
                recs.push(person_record(w, p));
            }
            let mut lead = vec![];
            for ui in 0..w.units.len() {
                // The kernel's rule (`Sim::acting_leader`): who his men take as leader, which
                // passes over a routed leader and waits for the successor to know.
                let l = sim.acting_leader(rb_core::UnitId(ui as u32)).map_or(-1, |m| m.0 as i64);
                if l != last_leader[ui] { lead.push(format!("{ui},{l}")); last_leader[ui] = l; }
            }
            // Smoke clouds: a keyed sample when the quantised state changed and at least
            // SMOKE_KEY_S since that cloud's previous key; "kx" lists clouds that are gone.
            const SMOKE_KEY_S: f64 = 2.0;
            // Keyed: every cloud's state goes to its keyer at each sample written; a cloud born
            // forces the sample.
            let mut smoke: Vec<String> = vec![];
            let mut alive = std::collections::BTreeSet::new();
            let (mut clouds, mut born) = (vec![], false);
            for c in &w.smoke {
                let id = (c.born * 10.0).round() as i64 * 1000 + c.source.map(|x| x.0 as i64).unwrap_or(999);
                alive.insert(id);
                if keyed {
                    let q = |x: f64| (x * 10.0).round() / 10.0;
                    clouds.push((id, [q(c.pos.x), q(c.pos.y), q(c.sigma_m), q(c.height_m), q(c.centre_depth)], c.kind as u8));
                    if !smoke_last.contains_key(&id) { born = true; smoke_last.insert(id, (w.t, String::new())); }
                    continue;
                }
                let rec = format!("{},{:.1},{:.1},{:.1},{:.1},{:.1},{}", id, c.pos.x, c.pos.y, c.sigma_m, c.height_m, c.centre_depth, c.kind as u8);
                let due = match smoke_last.get(&id) { None => true, Some((tl, r)) => w.t - tl >= SMOKE_KEY_S - 1e-6 && *r != rec };
                if due { smoke_last.insert(id, (w.t, rec.clone())); smoke.push(rec); }
            }
            let gone: Vec<i64> = smoke_last.keys().filter(|k| !alive.contains(k)).copied().collect();
            for k in &gone { smoke_last.remove(k); }
            // A quiet sample is skipped: nothing but movement since the last one written, no
            // combat for QUIET_S, and less than `thin` s since the last sample. A change of a
            // person's discrete state (posture, status, nerve, busy, ...; not the pace bits,
            // which flicker as men stop and start) or of his ammunition forces it.
            const PACE_BITS: i64 = 7 << 6;
            if keyed { near.flush(w.t, &mut effects.n2); }
            let quiet = o.thin > 0.0 && !carry_changed && end.is_none() && w.t - *last_sample < o.thin - 1e-6 && w.t - *last_combat >= QUIET_S
                && lead.is_empty() && smoke.is_empty() && !born && gone.is_empty() && effects.is_empty()
                && recs.iter().zip(last_rec.iter()).all(|(r, l)| l.is_some_and(|l| super::tracks::same_state(l[3], r[3], PACE_BITS) && l[4] == r[4]));
            if !quiet {
                *last_sample = w.t;
                // (a man waiting to arrive is not on the field: not in the samples until he is)
                if !w.arrivals.held.is_empty() { for i in 0..recs.len() { f2.absent(i, w.arrivals.held(i)); } }
                let si = f2.sample(w.t, &recs);
                for (l, r) in last_rec.iter_mut().zip(recs.iter()) { *l = Some(*r); }
                let rest = f2.rest(si);
                effects.flush(rest, keyed);
                if !lead.is_empty() { write!(rest, ",\"L\":[{}]", lead.join(",")).unwrap(); }
                for r in smoke { f2.cloud_key(si, r); }
                for (id, v, kind) in clouds { f2.cloud(si, id, v, kind); }
                for id in gone { f2.cloud_gone(si, id); }
            }
        }
        if sim.w.tick % ticks_per_s == 0 {
            if !start || bel.sampled_tick != Some(sim.w.tick) {
                bel.sample(&sim.w);
            }
            // (and every unit's formation state, horses or not: a body's halt, recoil or rally)
            horse_records(sim, hstat, hstat_last, uform, uform_last);
            if !sim.w.platforms.is_empty() {
                let row: Vec<String> = sim.w.platforms.iter().map(|p| {
                    let st = if p.destroyed { 3 } else if p.burning.is_some() { 2 } else if p.knocked_out { 1 } else { 0 };
                    format!("{:.1},{:.1},{:.3},{:.3},{}", p.pos.x, p.pos.y, p.heading, p.turret_bearing(), st)
                }).collect();
                ptrack.push(format!("[{:.1},{}]", sim.w.t, row.join(",")));
                ptask_last.resize(sim.w.platforms.len(), String::new());
                for k in 0..sim.w.platforms.len() {
                    let (why, tg, observer) = vtarget(&sim, k);
                    let rec = match tg { Some((kind, id, x, y)) => format!("\"{}\",\"{}\",{},{:.1},{:.1}", esc(why), kind, id, x, y), None => format!("\"{}\",\"\",-1,0,0", esc(why)) };
                    let rec = format!("{rec},{}", observer.map_or(-1, |p| i64::from(p.0)));
                    if ptask_last[k] != rec { ptask.push(format!("[{:.1},{},{}]", sim.w.t, k, rec)); ptask_last[k] = rec; }
                }
                let w = &sim.w;
                pstat_last.resize(w.platforms.len(), String::new());
                for (k, p) in w.platforms.iter().enumerate() {
                    let crew: Vec<String> = p.crew.iter().map(|c| c.map_or(-1, |c| c.0 as i64).to_string()).collect();
                    let hatch: Vec<&str> = p.hatch_open.iter().map(|h| if *h { "1" } else { "0" }).collect();
                    let comps: String = p.components.iter().map(|c| match c { rb_core::platform::CompState::Ok => 'O', rb_core::platform::CompState::Damaged => 'D', rb_core::platform::CompState::Destroyed => 'X' }).collect();
                    let ammo: Vec<String> = p.mounts.iter().map(|m| {
                        let st: Vec<String> = m.stowed.iter().map(|(r, n)| format!("[\"{}\",{}]", esc(w.catalogue.round(*r).name), n)).collect();
                        format!("[\"{}\",[{}],{}]", m.loaded.map_or(String::new(), |r| esc(w.catalogue.round(r).name)), st.join(","), m.belt)
                    }).collect();
                    // Fuel aboard, whole litres (-1: not tracked; docs/14 §13), after the ammunition.
                    let fuel = if p.fuel_l.is_finite() { p.fuel_l.floor() as i64 } else { -1 };
                    let rec = format!("{:.1},[{}],[{}],\"{}\",[{}],{}", (p.speed * 2.0).round() / 2.0, crew.join(","), hatch.join(","), comps, ammo.join(","), fuel);
                    if rec != pstat_last[k] { pstat.push(format!("[{:.1},{},{}]", w.t, k, rec)); pstat_last[k] = rec; }
                }
                pgun_last.resize(w.platforms.len(), String::new());
                for (k, p) in w.platforms.iter().enumerate() {
                    let Some(g) = &p.gun else { continue };
                    let srv: Vec<String> = rb_sim::kernel::atgun::servers(w, p).iter().map(|m| m.0.to_string()).collect();
                    let rec = format!("{},{:.2},{},{:.2},[{}],{:.1},{},{}", g.mode.code(), rb_core::geom::angle_diff(p.heading + std::f64::consts::PI, 0.0), g.dug_in as u8, p.sink_m, srv.join(","),
                        if p.last_fired > -1e8 { p.last_fired } else { -1.0 }, g.pushing as u8, p.slew_to.map_or("null".to_string(), |b| format!("{b:.2}")));
                    if rec != pgun_last[k] { pgun.push(format!("[{:.1},{},{}]", w.t, k, rec)); pgun_last[k] = rec; }
                }
            }
            if !o.no_legacy {
                write!(s, "{{\"t\":{:.1},\"p\":[", sim.w.t).unwrap();
                for p in &sim.w.persons {
                    let st = if p.body.dead { 3 } else if p.is_casualty() { 2 } else if p.body.is_wounded() { 1 } else { 0 };
                    let nv = p.nerve.state.code();
                    let po = match p.posture { Posture::Standing => 0, Posture::Kneeling => 1, Posture::Prone => 2 };
                    let lod = (sim.w.unit(p.unit).fidelity == rb_core::org::Fidelity::Element) as u8;
                    // V1 has no departure marker. Freeze its last local coordinates.
                    let pos = if sim.airlift().is_some_and(|a| a.patient == p.id) && sim.w.arrivals.held(p.id.0 as usize) {
                        let off = rb_core::arrival::HOLD_OFFSET_M;
                        p.pos - rb_core::V2::new(off, off)
                    } else { p.pos };
                    write!(s, "[{:.1},{:.1},{},{},{},{:.2},{}],", pos.x, pos.y, st, nv, po, p.nerve.suppression, lod).unwrap();
                }
                s.pop();
                let smoke: Vec<String> = sim.w.smoke.iter().map(|c| format!("[{:.1},{:.1},{:.1},{:.2}]", c.pos.x, c.pos.y, c.sigma_m, c.centre_depth)).collect();
                write!(s, "],\"shots\":[{}],\"booms\":[{}],\"smoke\":[{}]}},", shots.join(","), booms.join(","), smoke.join(",")).unwrap();
                *first = false;
            }
            shots.clear(); booms.clear();
            if let Some(oc) = end { return Some(oc) }
        }
        None
    }

    /// The finished document. `outcome`: the run's (`{:?}`), "" for one still running.
    pub fn finish(mut self, sim: &rb_sim::Sim, outcome: &str) -> String {
        let s = std::mem::take(&mut self.s);
        let f2 = std::mem::replace(&mut self.f2, super::tracks::Frames::new(0, false));
        self.assemble(s, f2, sim, outcome)
    }

    fn assemble(&self, mut s: String, f2: super::tracks::Frames, sim: &rb_sim::Sim, outcome: &str) -> String {
        use std::fmt::Write as _;
        let esc = super::json_esc;
        let Recorder { o, scenario, summary, orders0, first, ptrack, pshots, pstat, ptask, pgun, hstat, uform, bel, .. } = self;
        let keyed = f2.keyed();
        if !first { s.pop(); }
        if !self.distances.is_empty() {
            write!(s, "],\"distances\":[{}", self.distances.iter().map(f64::to_string).collect::<Vec<_>>().join(",")).unwrap();
        }
        if !self.motion_history.is_empty() {
            write!(s, "],\"motion_history\":[{}", self.motion_history).unwrap();
        }
        write!(s, "],\"frames2\":[{}],\"events\":[", f2.finish()).unwrap();
        let w = &sim.w;
        let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name).replace('"', "'") };
        let mut ev2 = String::new();
        for (event_index, e) in w.log.events.iter().enumerate() {
            let l = match e {
                Event::Hit { t, shooter, victim, region, range_m, .. } => Some((*t, format!("{} hits {} ({:?}) at {:.0} m", name(*shooter), name(*victim), region, range_m), "hit", Some(*shooter), Some(*victim))),
                Event::Died { t, who } => Some((*t, format!("{} died", name(*who)), "died", Some(*who), None)),
                Event::Incapacitated { t, who } => Some((*t, format!("{} is down", name(*who)), "down", Some(*who), None)),
                Event::NerveChange { t, who, to, .. } => Some((*t, format!("{} is {:?}", name(*who), to), "nerve", Some(*who), None)),
                Event::MsgSent { t, sender, channel, summary, .. } => Some((*t, format!("{} ({:?}): {}", name(*sender), channel, summary).replace('"', "'"), "say", Some(*sender), None)),
                Event::Succession { t, unit, new_leader } => Some((*t, format!("{} now led by {}", w.unit(*unit).name, name(*new_leader)), "command", Some(*new_leader), None)),
                Event::Surrendered { t, who } => {
                    let by = super::prisoners::captor(&w.log.events, event_index);
                    let text = match by {
                        Some(p) => format!("{} taken prisoner by {}", name(*who), name(p)),
                        None => format!("{} surrenders", name(*who)),
                    };
                    Some((*t, text, "surrender", Some(*who), by))
                }
                Event::FidelityChange { t, unit, to } => Some((*t, format!("{} simulated as {:?}", w.unit(*unit).name, to), "lod", None, None)),
                Event::Grenade { t, thrower, .. } => Some((*t, format!("{} throws a grenade", name(*thrower)), "grenade", Some(*thrower), None)),
                Event::Smoke { t, thrower, .. } => Some((*t, format!("{} throws smoke", name(*thrower)), "smoke", Some(*thrower), None)),
                Event::CasualtyCarry { t, carrier, patient, carrying } => Some((*t,
                    format!("{} {} {}", name(*carrier), if *carrying { "lifts" } else { "sets down" }, name(*patient)),
                    "care", Some(*carrier), Some(*patient))),
                // Vehicles (events2 only, kind "vehicle"; docs/14).
                Event::PlatformHit { t, platform, by, round, part, face, los_mm, pen_mm, perforated, range_m } => Some((*t, format!("{} hit by {} ({}) on {:?} {:?} at {:.0} m: {:.0} mm vs {:.0} mm{}", w.platforms[platform.0 as usize].name, name(*by), round, part, face, range_m, los_mm, pen_mm, if *perforated { ", perforated" } else { "" }), "vehicle", Some(*by), None)),
                Event::PlatformState { t, platform, what } => Some((*t, format!("{}: {}", w.platforms[platform.0 as usize].name, what), "vehicle", None, None)),
                Event::Dismounted { t, who, platform } => Some((*t, format!("{} gets out of {}", name(*who), w.platforms[platform.0 as usize].name), "vehicle", Some(*who), None)),
                Event::RunOver { t, platform, who } => Some((*t, format!("{} run over by {}", name(*who), w.platforms[platform.0 as usize].name), "vehicle", Some(*who), None)),
                Event::Missile { t, serial, platform, by, what, .. } => Some((*t, format!("{} missile #{serial}: {what}", w.platforms[platform.0 as usize].name), "vehicle", Some(*by), None)),
                // Horses (docs/22): kernel notes "horse: ...", events2 kind "horse".
                Event::Note { t, who, text } if text.starts_with("horse: ") => Some((*t, format!("{}: {}", who.map_or(String::new(), name), &text[7..]), "horse", *who, None)),
                Event::WallDamaged { t, at, state, open_m } => Some((*t, format!("wall {} at ({:.0}, {:.0}), {:.1} m open", rb_core::terrain::wall_state_name(*state), at.x, at.y, open_m), "wall", None, None)),
                _ => None,
            };
            if let Some((t, l, kind, a, b)) = l {
                // v1 event list: only the kinds it always had.
                // (keyed and --no-legacy: none, as the v1 frames)
                if !matches!(kind, "down" | "vehicle" | "care") && !(keyed && o.no_legacy) { write!(s, "[{:.1},\"{}\"],", t, esc(&l)).unwrap(); }
                let id = |x: Option<rb_core::PersonId>| x.map(|p| p.0 as i64).unwrap_or(-1);
                write!(ev2, "[{:.2},\"{}\",{},{},\"{}\"],", t, kind, id(a), id(b), esc(&l)).unwrap();
            }
        }
        if s.ends_with(',') { s.pop(); }
        ev2.pop();
        let (msgs, reasons, trace) = super::trace::trace_json_with(w, orders0, &bel.reports(w));
        write!(s, "],\"msgs\":[{msgs}],\"reasons\":[{reasons}],\"trace\":[{trace}]").unwrap();
        if !w.platforms.is_empty() { write!(s, ",{},\"pshots\":[{}],\"pstat\":[{}],\"ptask\":[{}],\"pgun\":[{}]", platforms_json(w, ptrack), pshots.join(","), pstat.join(","), ptask.join(","), pgun.join(",")).unwrap(); }
        if !w.missiles.done.is_empty() || !w.missiles.flying.is_empty() { write!(s, ",\"missiles\":[{}]", missiles_json(w)).unwrap(); }
        if !w.riders.is_empty() { write!(s, ",{},\"hstat\":[{}],\"uform\":[{}]", horses_json(w), hstat.join(","), uform.join(",")).unwrap(); }
        else if !uform.is_empty() { write!(s, ",\"uform\":[{}]", uform.join(",")).unwrap(); }
        // field engineering (docs/20 §8): wire, gaps, caught men, known minefields, mines, lanes
        if let Some(j) = super::engineering::engineering_json(w) { write!(s, ",\"engineering\":{j}").unwrap(); }
        bel.write(&mut s);
        // What happened, from the run's record (`super::moments`; render/SCHEMA.md `moments`).
        s.push_str(&super::moments::moments_json(w, &sim.stats));
        super::prisoners::write_prisoners(&mut s, &w.log.events);
        super::horse_contacts::write_contacts(&mut s, &sim.horse_contacts);
        write_exercise(&mut s, sim);
        if !outcome.is_empty() {
            write!(s, r#","stop":{}"#, super::stop_json(sim)).unwrap();
        }
        write!(s, ",\"events2\":[{ev2}],\"outcome\":\"{}\",\"scenario\":\"{}\",\"summary\":\"{}\",\"duration\":{:.1}}}", outcome, esc(scenario), esc(summary), sim.w.t).unwrap();
        s
    }
}

type Target = (&'static str, i64, f64, f64);

fn vtarget(sim: &rb_sim::Sim, k: usize) -> (&'static str, Option<Target>, Option<rb_core::PersonId>) {
    // Record who actually holds command, including relief
    // after a casualty or a crew member leaving the vehicle.
    let pl = &sim.w.platforms[k];
    let observer = if pl.gun.is_some() {
        pl.unit.and_then(|u| sim.w.unit(u).members.iter().copied().find(|&p| {
            let man = sim.w.person(p);
            man.billet.is_leader() && man.can_act()
        })).or_else(|| rb_sim::kernel::atgun::servers(&sim.w, pl).first().copied())
    } else {
        rb_sim::kernel::platform::crew_rep(&sim.w, pl)
    };
    let (why, tg) = observer.and_then(|id| sim.controllers[id.0 as usize].vehicle_task())
        .map(|(why, point)| (why, point.and_then(|p| aim_point(&sim.w, p))))
        .unwrap_or(("", None));
    (why, tg, observer)
}

/// A vehicle's current target as [kind, id, x, y]: "v" a vehicle (platform index), "p" a
/// person (index), "a" a point, "" none.
fn aim_point(w: &rb_core::World, point: rb_core::control::AimPoint) -> Option<Target> {
    Some(match point {
        rb_core::control::AimPoint::Area(p) => ("a", -1, p.x, p.y),
        rb_core::control::AimPoint::Contact(key) => match rb_core::platform::key_platform(key) {
            Some(pid) if (pid.0 as usize) < w.platforms.len() => { let q = w.platforms[pid.0 as usize].pos; ("v", pid.0 as i64, q.x, q.y) }
            _ if (key.0 as usize) < w.persons.len() => { let q = w.persons[key.0 as usize].pos; ("p", key.0 as i64, q.x, q.y) }
            _ => ("", -1, 0.0, 0.0),
        },
    }).filter(|x| !x.0.is_empty())
}

pub(crate) fn write_exercise(s: &mut String, sim: &rb_sim::Sim) {
    s.push_str(&care_json(&sim.w.log.events, sim.litter_patient()));
    if let Some(flight) = sim.airlift() { write_airlift(s, flight); }
    if let Some(g) = sim.grounds.as_deref() { super::grounds::write_grounds(s, g); }
    if let Some(watch) = sim.relief.as_deref() { super::relief::write(s, watch); }
}

/// Observer record of the local flight and actual service transitions.
fn write_airlift(s: &mut String, flight: &rb_sim::airlift::Flight) {
    use std::fmt::Write;
    write!(s, r#","airlift":{{"patient":{},"pad":[{},{}],"load_s":{},"events":["#,
        flight.patient.0, flight.pad.x, flight.pad.y, flight.load_s()).unwrap();
    for (i, (t, phase)) in flight.events.iter().enumerate() {
        if i > 0 { s.push(','); }
        write!(s, r#"[{t:.1},"{phase:?}"]"#).unwrap();
    }
    s.push_str(r#"],"track":["#);
    for (i, p) in flight.track.iter().enumerate() {
        if i > 0 { s.push(','); }
        write!(s, "[{:.1},{:.3},{:.3},{:.4}]", p.t, p.y, p.altitude, p.pitch).unwrap();
    }
    s.push(']');
    if let Some(t) = flight.available_again_s {
        write!(s, r#","available_again_s":{t}"#).unwrap();
    }
    s.push('}');
}

/// One half-open interval per carrier and patient, in pickup order. An open interval means the
/// replay finished with that carrier still attached.
fn care_json(events: &[Event], litter_patient: Option<rb_core::PersonId>) -> String {
    use std::fmt::Write as _;
    let mut intervals = Vec::new();
    let mut active = BTreeMap::new();
    for event in events {
        let Event::CasualtyCarry { t, carrier, patient, carrying } = *event else { continue };
        let pair = (carrier, patient);
        if carrying {
            active.insert(pair, intervals.len());
            intervals.push((pair, t, None));
        } else if let Some(i) = active.remove(&pair) {
            intervals[i].2 = Some(t);
        }
    }
    if intervals.is_empty() { return String::new() }
    let mut json = String::from(",\"care\":[");
    for ((carrier, patient), pickup, release) in intervals {
        let release = release.map_or_else(|| "null".into(), |t| format!("{t:.3}"));
        let litter = if Some(patient) == litter_patient { ",\"litter\":true" } else { "" };
        write!(json, "{{\"carrier\":{},\"patient\":{},\"pickup_s\":{pickup:.3},\"release_s\":{release}{litter}}},", carrier.0, patient.0).unwrap();
    }
    json.pop();
    json.push(']');
    json
}

#[cfg(test)]
mod terrain_tests {
    use super::*;
    use rb_core::terrain::{Going, Terrain};

    #[test]
    fn ways_preserve_the_current_grid_not_the_palette_order() {
        let mut t = Terrain::flat(4.0, 1.0, 1.0);
        let mut out = String::new();
        append_ways(&mut out, &t);
        assert!(out.is_empty());
        let road = Going::kind("road").unwrap();
        let track = Going::kind("track").unwrap();
        t.set_going(0, road);
        t.set_going(0, Going::OPEN);
        append_ways(&mut out, &t);
        assert!(out.is_empty(), "replaced road");
        t.set_going(1, Going::kind("forest").unwrap());
        t.set_going(3, road);
        t.set_going(4, track);
        t.set_going(5, track);
        t.set_going(9, road);
        append_ways(&mut out, &t);
        assert_eq!(out, ",\"way\":[0,3,2,1,1,2,0,3,2,1]");
    }
}

#[cfg(test)]
mod care_tests {
    use super::*;
    use rb_core::PersonId;

    #[test]
    fn carry_intervals_preserve_the_pair_and_each_release() {
        let event = |t, carrier, patient, carrying| Event::CasualtyCarry {
            t, carrier: PersonId(carrier), patient: PersonId(patient), carrying,
        };
        let events = [
            event(1.0, 2, 4, true),
            event(2.0, 3, 4, true),
            event(3.0, 2, 4, false),
            event(3.0, 2, 5, true),
            event(4.0, 3, 4, false),
        ];
        assert_eq!(care_json(&[], None), "");
        assert_eq!(care_json(&events, Some(PersonId(4))).matches("\"litter\":true").count(), 2);
        assert_eq!(care_json(&events, None), concat!(
            ",\"care\":[",
            "{\"carrier\":2,\"patient\":4,\"pickup_s\":1.000,\"release_s\":3.000},",
            "{\"carrier\":3,\"patient\":4,\"pickup_s\":2.000,\"release_s\":4.000},",
            "{\"carrier\":2,\"patient\":5,\"pickup_s\":3.000,\"release_s\":null}]",
        ));
    }
}

/// Whether tick `tick` carries a track sample at `hz` samples a second of `ticks_per_s` ticks:
/// the ticks where the count of samples due, floor(tick · hz / ticks_per_s), steps up (an
/// integer phase accumulator), so a second holds exactly `hz` samples at any rate, each at the
/// tick nearest after its due time; every tick at `hz >= ticks_per_s`. At 1, 2, 5 and 10 Hz of
/// 10 ticks a second these are every 10th, 5th, 2nd tick and every tick, as before; 4 and 6 Hz
/// were every 2nd and every tick (5 and 10 samples a second: review 938cc52, finding 6).
/// `horses` (docs/22 §7, render/SCHEMA.md): one entry per horse, [rider, type, blade, lance,
/// withers_m, length_m, width_m]: the horse a man rides from the start.
fn horses_json(w: &rb_core::World) -> String {
    let esc = super::json_esc;
    let v: Vec<String> = w.riders.iter().enumerate().filter_map(|(i, r)| r.as_ref().map(|r| {
        let (bid, lance) = r.blade.map_or(("", false), |b| (b.id, b.lance));
        format!("[{},\"{}\",\"{}\",{},{:.2},{:.2},{:.2}]", i, esc(r.horse.ty.id), esc(bid), lance as u8, r.horse.ty.withers_m, r.horse.ty.length_m, r.horse.ty.width_m)
    })).collect();
    format!("\"horses\":[{}]", v.join(","))
}

/// `hstat` and `uform` records (docs/22 §7): [t, rider, gait, state, mounted, x, y, heading]
/// when the horse's gait (rb-core mount `Gait::code`), state (`HorseState::code`) or rider
/// changes (x, y, heading: the horse's own, where it lies when not under its rider); [t, unit,
/// state] when the formation state its leader's controller reports changes ("" none).
fn horse_records(sim: &rb_sim::Sim, hstat: &mut Vec<String>, last: &mut Vec<String>, uform: &mut Vec<String>, ulast: &mut Vec<&'static str>) {
    let w = &sim.w;
    last.resize(w.riders.len(), String::new());
    for (i, r) in w.riders.iter().enumerate() {
        let Some(r) = r else { continue };
        let h = &r.horse;
        let on = r.mounted && !h.down;
        let key = format!("{},{},{}", h.gait().code(), h.state().code(), on as u8);
        if key != last[i] {
            let (pos, hd) = if on { (w.persons[i].pos, w.persons[i].facing) } else { (h.pos, h.heading) };
            hstat.push(format!("[{:.1},{},{},{:.1},{:.1},{:.3}]", w.t, i, key, pos.x, pos.y, hd));
            last[i] = key;
        }
    }
    ulast.resize(w.units.len(), "");
    for u in &w.units {
        let st = w.unit_leader(u.id).and_then(|l| sim.controllers.get(l.0 as usize)).and_then(|c| c.formation_state()).unwrap_or("");
        let k = u.id.0 as usize;
        if st != ulast[k] { uform.push(format!("[{:.1},{},\"{}\"]", w.t, k, st)); ulast[k] = st; }
    }
}

pub(crate) fn sample_due(tick: u64, hz: u64, ticks_per_s: u64) -> bool {
    hz >= ticks_per_s || (tick * hz) % ticks_per_s < hz
}

/// The kernel's first knockout rule and the state of the seats then.
/// A later fire or exit can make the final platform record misleading.
fn loss_json(loss: &rb_core::platform::KnockoutRecord) -> String {
    use rb_core::platform::{CrewCondition as C, KnockoutRule as R};
    let why = match loss.rule {
        R::TargetPerforated => "target_perforated",
        R::Destroyed => "destroyed",
        R::Burning => "burning",
        R::GunDisabled => "gun_disabled",
        R::ImmobileAndDisarmed => "immobile_and_disarmed",
        R::NoAbleCrew => "no_able_crew",
    };
    let seats = loss.crew.iter().map(|seat| {
        let Some((id, condition)) = seat else { return "null".to_owned() };
        let status = match condition {
            C::Able => "able",
            C::Dead => "dead",
            C::Unconscious => "unconscious",
            C::OutOfAction => "out_of_action",
            C::CannotWalk => "cannot_walk",
            C::UnableToAct => "unable_to_act",
        };
        format!(r#"[{},"{status}"]"#, id.0)
    }).collect::<Vec<_>>().join(",");
    format!(r#","loss":{{"t":{:.2},"rule":"{why}","crew":[{seats}],"perforations":{}}}"#, loss.t, loss.perforations)
}

/// Vehicles of a replay (render/SCHEMA.md "platforms", docs/14): each vehicle's type and
/// dimensions, crew by seat (person indices), parts and their state at the end, hits with local
/// geometry while available, and `ptrack`: per second [t, x, y, heading, turret bearing, state, ...].
fn platforms_json(w: &rb_core::World, ptrack: &[String]) -> String {
    use std::fmt::Write as _;
    let esc = super::json_esc;
    let mut s = String::from("\"platforms\":[");
    // Replays keep the whole event log. Beyond the detail limit it still
    // identifies the shooter and the struck slot, but has no local point.
    // Count by platform in log order, including multiple hits in one tick.
    let mut tails = vec![String::new(); w.platforms.len()];
    if w.platforms.iter().any(|p| p.impacts.count as usize > p.hits.len()) {
        let mut seen = vec![0; w.platforms.len()];
        for event in &w.log.events {
            let Event::PlatformHit { t, platform, by, round, perforated, range_m, .. } = event else { continue };
            let k = platform.0 as usize;
            seen[k] += 1;
            if seen[k] <= w.platforms[k].hits.len() { continue }
            let tail = &mut tails[k];
            if tail.is_empty() { tail.push_str(r#","later_hits":["#); }
            write!(tail, "[{t:.2},{},\"{}\",{perforated},{range_m:.0}],", by.0, esc(round)).unwrap();
        }
    }
    for (p, mut later) in w.platforms.iter().zip(tails) {
        if !later.is_empty() { later.pop(); later.push(']'); }
        let ty = w.catalogue.platform(p.ty);
        let tur = ty.turret.map_or("null".to_string(), |t| format!("{{\"length_m\":{:.2},\"width_m\":{:.2},\"height_m\":{:.2},\"ring_x_m\":{:.2}}}", t.length_m, t.width_m, t.height_m, t.ring_x_m));
        let crew: Vec<String> = ty.slots.iter().zip(&p.crew).map(|(sl, c)| format!("[\"{}\",{}]", esc(sl.role.name()), c.map_or(-1, |c| c.0 as i64))).collect();
        let comps: Vec<String> = ty.components.iter().zip(&p.components).map(|(c, st)| format!("[\"{}\",\"{:?}\",\"{:?}\",[{:.2},{:.2},{:.2}],{:.2},\"{:?}\"]", esc(c.name), c.kind, c.part, c.at.x, c.at.y, c.at.z, c.radius_m, st)).collect();
        let hits: Vec<String> = p.hits.iter().map(|h| format!("[{:.2},{},\"{}\",\"{:?}\",\"{:?}\",[{:.2},{:.2},{:.2}],{:.0},{:.0},{:.0},{},{:.0},{},\"{}\",{:.0}]",
            h.t, h.by.0, esc(h.round), h.part, h.face, h.at.x, h.at.y, h.at.z, h.plate_mm, h.los_mm, h.pen_mm, h.perforated, h.range_m, h.nearest.map_or(-1, |n| n as i64), esc(&h.effects.join("; ")), h.obliquity.to_degrees())).collect();
        let slots: Vec<String> = ty.slots.iter().map(|sl| format!("[\"{}\",\"{:?}\",[{:.2},{:.2},{:.2}],{},{:.2}]", esc(sl.role.name()), sl.part, sl.seat.x, sl.seat.y, sl.seat.z, sl.hatch, sl.eye_open_z)).collect();
        let mounts: Vec<String> = ty.mounts.iter().map(|m| format!("[\"{}\",\"{:?}\",[{:.2},{:.2},{:.2}],\"{}\"]", esc(m.name), m.part, m.at.x, m.at.y, m.at.z, match m.armament { rb_core::platform::Armament::Gun { .. } => "gun", rb_core::platform::Armament::Mg { .. } => "mg" })).collect();
        let state = if p.destroyed { "destroyed" } else if p.burning.is_some() { "burning" } else if p.knocked_out { "knocked_out" } else { "running" };
        // A towed gun (docs/21): carriage traverse, its detachment (person indices, post order).
        let gun = match (ty.gun, p.unit, &p.gun) {
            (Some(spec), Some(u), Some(_)) => format!(",\"gun\":{{\"arc_deg\":{:.1},\"crew_full\":{},\"detachment\":[{}]}}", ty.mounts.first().map_or(0.0, |m| m.arc_half.to_degrees()), spec.crew_full,
                w.unit(u).members.iter().map(|m| m.0.to_string()).collect::<Vec<_>>().join(",")),
            _ => String::new(),
        };
        let loss = p.loss.as_deref().map(loss_json).unwrap_or_default();
        let target = if p.target { ",\"target\":true" } else { "" };
        write!(s, "{{\"name\":\"{}\",\"type\":\"{}\",\"class\":\"{}\",\"side\":{},\"hull\":{{\"length_m\":{:.2},\"width_m\":{:.2},\"height_m\":{:.2},\"clearance_m\":{:.2}}},\"turret\":{},\"crew\":[{}],\"components\":[{}],\"hits\":[{}],\"state\":\"{}\",\"slots\":[{}],\"mounts\":[{}]{gun}{target}{later}{loss}}},",
            esc(&p.name), esc(ty.name), esc(ty.class.name()), p.side.0, ty.hull.length_m, ty.hull.width_m, ty.hull.height_m, ty.hull.clearance_m, tur, crew.join(","), comps.join(","), hits.join(","), state, slots.join(","), mounts.join(",")).unwrap();
    }
    s.pop();
    write!(s, "],\"ptrack\":[{}]", ptrack.join(",")).unwrap();
    s
}

/// Guided missiles' flights (docs/66 §1; render/SCHEMA.md `missiles`): flown ones, then any still in
/// flight at the end ("in flight", ended at the end, its last place).
fn missiles_json(w: &rb_core::world::World) -> String {
    use rb_core::guided::{MissileFlight, MissileTarget};
    let esc = super::json_esc;
    let p3 = |v: rb_core::geom::V3| format!("[{:.1},{:.1},{:.2}]", v.x, v.y, v.z);
    let flying = w.missiles.flying.iter().map(|m| MissileFlight { serial: m.serial, platform: m.platform, mount: m.mount, operator: m.operator, round: w.catalogue.round(m.round).name,
        target: m.target, launched: m.launched, from: m.from, track: m.track.clone(), ended: w.t, end: m.pos, how: "in flight", lost: m.lost });
    w.missiles.done.iter().cloned().chain(flying).map(|f| {
        let target = match f.target { MissileTarget::Platform(p) => format!("[\"v\",{}]", p.0), MissileTarget::Point(a) => format!("[\"a\",{:.1},{:.1}]", a.x, a.y) };
        let track: Vec<String> = f.track.iter().map(|(t, p)| format!("[{:.2},{:.1},{:.1},{:.2}]", t, p.x, p.y, p.z)).collect();
        let lost = f.lost.map_or("null".to_string(), |(t, why)| format!("[{:.2},\"{}\"]", t, esc(why)));
        format!("{{\"serial\":{},\"platform\":{},\"mount\":{},\"operator\":{},\"round\":\"{}\",\"target\":{},\"launched\":{:.2},\"from\":{},\"track\":[{}],\"ended\":{:.2},\"end\":{},\"how\":\"{}\",\"lost\":{}}}",
            f.serial, f.platform.0, f.mount, f.operator.0, esc(f.round), target, f.launched, p3(f.from), track.join(","), f.ended, p3(f.end), f.how, lost)
    }).collect::<Vec<_>>().join(",")
}

#[test]
fn impacts_beyond_the_detail_limit_are_counted_and_replayed_once() {
    use rb_core::platform::{Face, Part, Platform, PlatformHit};
    use rb_core::{PersonId, V3};
    use rb_sim::stats::{summarise, Stats};

    let sc = rb_sim::scenario::find("brecourt").unwrap();
    let mut w = (sc.build)(&Default::default(), &(sc.terrain)());
    // Interleave two platforms. They can even share a display name. One
    // fills its detail list exactly, and the other takes two further hits.
    w.platforms[1].name = w.platforms[0].name.clone();
    let hit = PlatformHit {
        t: 1.0, by: PersonId(0), round: "test", part: Part::Hull, face: Face::Side,
        at: V3::new(0.0, 0.0, 0.0), plate_mm: 10.0, obliquity: 0.0, los_mm: 10.0,
        pen_mm: 5.0, perforated: false, range_m: 20.0, nearest: None, effects: vec![],
    };
    let impact = |platform, t, perforated| Event::PlatformHit {
        t, platform, by: hit.by, round: hit.round, part: hit.part, face: hit.face,
        los_mm: hit.los_mm, pen_mm: hit.pen_mm, perforated, range_m: hit.range_m,
    };
    let limit = Platform::HIT_DETAIL_LIMIT;
    for _ in 0..limit {
        for p in &mut w.platforms[..2] {
            p.record_hit(hit.clone());
            w.log.events.push(impact(p.id, 1.0, false));
        }
    }
    assert!(!platforms_json(&w, &[]).contains("later_hits"));
    for _ in 0..2 {
        w.platforms[1].record_hit(PlatformHit { t: 2.0, perforated: true, ..hit.clone() });
        w.log.events.push(impact(w.platforms[1].id, 2.0, true));
    }
    w.platforms[1].record_hit(PlatformHit { t: 3.0, ..hit.clone() });
    w.log.events.push(impact(w.platforms[1].id, 3.0, false));
    w.t = 3.0;
    assert_eq!(w.platforms[0].impacts.count as usize, limit);
    let p = &w.platforms[1];
    assert_eq!(p.hits.len(), limit);
    assert_eq!(p.impacts.hit_at, Some(3.0));
    let last = p.impacts.last_perforation.unwrap();
    assert_eq!((last.t, last.by, last.range_m), (2.0, hit.by, hit.range_m));
    assert_eq!(p.impacts.count as usize, limit + 3);
    let r = summarise(&w, &Stats::default(), Outcome::TimeLimit, 1, 0.0);
    assert_eq!(r.vehicles.strikes.iter().sum::<u32>() as usize, limit * 2 + 3);
    assert_eq!(r.vehicles.perforations.iter().sum::<u32>(), 2);
    let json = platforms_json(&w, &[]);
    assert_eq!(json.matches("later_hits").count(), 1);
    assert!(json.contains(r#""later_hits":[[2.00,0,"test",true,20],[2.00,0,"test",true,20],[3.00,0,"test",false,20]]"#));
}

#[test]
fn knockout_replays_include_empty_seats_and_the_original_rule() {
    use rb_core::platform::{CrewCondition, KnockoutRecord, KnockoutRule};
    let loss = KnockoutRecord {
        t: 485.5, rule: KnockoutRule::NoAbleCrew, perforations: 0, last_perforation: None,
        crew: vec![Some((rb_core::PersonId(158),CrewCondition::Unconscious)), None],
    };
    assert_eq!(loss_json(&loss), r#","loss":{"t":485.50,"rule":"no_able_crew","crew":[[158,"unconscious"],null],"perforations":0}"#);
}
