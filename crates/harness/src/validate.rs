//! `rb validate`: engagement-level checks against docs/03-sources-and-vignettes.md section 4.
//! The bands (limits, labels, sources, metric arguments) are the era pack's
//! (`validation.toml`, docs/06 §3.7 and step 6); the metrics are computed here, a registry of
//! named functions over run summaries: each module of `validate/` lists its own
//! (`pub const METRICS: &[Metric]`), and [`MODULES`] lists the modules. Adding a metric is one
//! entry in the module it belongs to; a new module is one line in [`MODULES`]. Band metric
//! names, scopes and arguments are checked against the registry before any run ([`check`],
//! also `rb check-pack`).
use crate::report::observation;
use rb_data::bands::Band;
use rb_sim::stats::{RunSummary, RANGE_BINS, RANGE_BIN_M};
use std::cell::RefCell;

pub mod battle;
pub mod cavalry;
pub mod events;
pub mod general;
pub mod lethality;
pub mod line;
pub mod acw;
pub mod ph;

/// The metric modules, in report order.
pub const MODULES: &[&[Metric]] = &[lethality::METRICS, ph::METRICS, battle::METRICS, line::METRICS, cavalry::METRICS, acw::METRICS, general::METRICS, events::METRICS];

/// The runs a metric reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// Every run of every scenario of the pack (a band without `scenario`).
    All,
    /// The runs of the band's `scenario`.
    Scenario,
}

/// A validation metric: a named value over runs, which a band of `validation.toml` names.
pub struct Metric {
    pub name: &'static str,
    pub scope: Scope,
    /// Reads the pack's `[oro_ph]` reference table (checked only when a band uses the metric).
    pub oro_ph: bool,
    /// Checks the band's own arguments before any run (`None`: the metric takes none).
    pub args: Option<fn(&Band) -> Result<(), String>>,
    /// The value over `Ctx::runs`, as statistics over the runs and how the value follows from them
    /// ([`Stat`]): chunks of seeds pool exactly (`rb validate-quick`).
    pub value: fn(&Ctx, &Band) -> Stat,
}

/// How a metric's value follows from its statistics.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fin {
    /// `s0 / s1`.
    Ratio,
    /// `s0 / max(s1, 1)`.
    RatioMax1,
    /// `1 - s0 / s1`.
    OneMinusRatio,
    /// `(s0 / s2) / max(s1 / s2, 0.1)`: the ratio of two means over `s2` runs.
    MeansRatio,
    /// `s0 / s1`, NaN when `s1` is 0 (the mean of `s1` values summing to `s0`).
    Mean,
    /// The lowest (`PhMin`) or highest (`PhMax`) `c_i / max((s_2i / max(s_2i+1, 1)), 1e-9)`
    /// over the constants `c` (the `[oro_ph]` reference per range bin; hits, rounds per bin).
    PhMin,
    PhMax,
    /// The quantile `consts[0]` of the observations stored in `sums`.
    Quantile,
}

impl Fin {
    const ALL: [Fin; 8] = [Fin::Ratio, Fin::RatioMax1, Fin::OneMinusRatio, Fin::MeansRatio, Fin::Mean, Fin::PhMin, Fin::PhMax, Fin::Quantile];
    fn name(self) -> &'static str {
        match self { Fin::Ratio => "ratio", Fin::RatioMax1 => "ratio-max1", Fin::OneMinusRatio => "one-minus-ratio", Fin::MeansRatio => "means-ratio", Fin::Mean => "mean", Fin::PhMin => "ph-min", Fin::PhMax => "ph-max", Fin::Quantile => "quantile" }
    }
}

/// A metric over a set of runs as sufficient statistics and constants (`consts`, the same for
/// every set). `sums` is additive except for quantiles, where it holds individual observations.
/// Pooling chunks of seeds gives the same value as full validation over the combined runs.
#[derive(Clone, PartialEq, Debug)]
pub struct Stat { pub fin: Fin, pub sums: Vec<f64>, pub consts: Vec<f64> }

impl Stat {
    pub fn new(fin: Fin, sums: Vec<f64>) -> Stat { Stat { fin, sums, consts: vec![] } }

    /// The metric's value.
    pub fn value(&self) -> f64 {
        let s = &self.sums;
        match self.fin {
            Fin::Ratio => s[0] / s[1],
            Fin::RatioMax1 => s[0] / s[1].max(1.0),
            Fin::OneMinusRatio => 1.0 - s[0] / s[1],
            Fin::MeansRatio => (s[0] / s[2]) / (s[1] / s[2]).max(0.1),
            Fin::Mean => if s[1] == 0.0 { f64::NAN } else { s[0] / s[1] },
            Fin::PhMin | Fin::PhMax => {
                let r = self.consts.iter().enumerate().map(|(i, o)| o / (s[2 * i] / s[2 * i + 1].max(1.0)).max(1e-9));
                if self.fin == Fin::PhMin { r.fold(f64::INFINITY, f64::min) } else { r.fold(0.0, f64::max) }
            }
            Fin::Quantile => crate::report::q(&self.sums, self.consts[0]),
        }
    }

    /// The stat of the runs of both (same metric and constants).
    pub fn pool(&self, o: &Stat) -> Result<Stat, String> {
        let mut result = self.clone();
        result.merge(o)?;
        Ok(result)
    }

    // Accumulate in place so pooling many seeds never recopies the quantile prefix.
    fn merge(&mut self, o: &Stat) -> Result<(), String> {
        if self.fin != o.fin || self.consts != o.consts || (self.fin != Fin::Quantile && self.sums.len() != o.sums.len()) {
            return Err(format!("stats of different metrics: {self:?} and {o:?}"));
        }
        if self.fin == Fin::Quantile {
            self.sums.extend_from_slice(&o.sums);
        } else {
            for (a, b) in self.sums.iter_mut().zip(&o.sums) { *a += b; }
        }
        Ok(())
    }

    /// One line, full precision: `FIN SUMS CONSTS` (comma-separated, `-` when empty).
    pub fn line(&self) -> String {
        let list = |v: &[f64]| if v.is_empty() { "-".to_string() } else { v.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(",") };
        format!("{} {} {}", self.fin.name(), list(&self.sums), list(&self.consts))
    }

    /// The stat of a `line`.
    pub fn parse(l: &str) -> Option<Stat> {
        let mut w = l.split_whitespace();
        let fin = w.next().and_then(|f| Fin::ALL.into_iter().find(|x| x.name() == f))?;
        let list = |s: &str| -> Option<Vec<f64>> { if s == "-" { Some(vec![]) } else { s.split(',').map(|x| x.parse().ok()).collect() } };
        let (sums, consts) = (list(w.next()?)?, list(w.next()?)?);
        let valid = match fin {
            Fin::Ratio | Fin::RatioMax1 | Fin::OneMinusRatio | Fin::Mean => sums.len() == 2,
            Fin::MeansRatio => sums.len() == 3,
            Fin::PhMin | Fin::PhMax => sums.len() == 2 * consts.len(),
            Fin::Quantile => consts.len() == 1 && (0.0..=1.0).contains(&consts[0]) && sums.iter().all(|x| x.is_finite()),
        };
        (valid && w.next().is_none()).then_some(Stat { fin, sums, consts })
    }
}

/// The prefix of the machine-readable line `rb validate --stats` prints after each band line:
/// `#stat LO HI VALUE FIN SUMS CONSTS | LABEL` (full precision; `rb validate-quick` reads it).
pub const STAT_PREFIX: &str = "#stat ";

/// Every metric of every module.
pub fn metrics() -> impl Iterator<Item = &'static Metric> { MODULES.iter().flat_map(|m| m.iter()) }

/// The metric `name` (of either scope: a name may have one of each, docs/38 §14).
pub fn find(name: &str) -> Option<&'static Metric> { metrics().find(|m| m.name == name) }

/// The metric a band names, of the band's scope (one scenario, or every scenario of the pack).
pub fn find_for(b: &Band) -> Option<&'static Metric> {
    let scope = if b.scenario.is_some() { Scope::Scenario } else { Scope::All };
    metrics().find(|m| m.name == b.metric && m.scope == scope)
}

/// What a metric reads: the runs (of the scope), the scenario's attacker (`Scope::Scenario`),
/// the `[oro_ph]` values (empty unless a band uses a metric that reads them).
pub struct Ctx<'a> {
    pub runs: &'a [&'a RunSummary],
    pub attacker: rb_core::Side,
    pub oro: &'a [f64],
    shown: &'a RefCell<Vec<&'static str>>,
}

impl Ctx<'_> {
    /// The sum of `f` over the runs, in run order.
    pub fn sum(&self, f: impl Fn(&RunSummary) -> f64) -> f64 { self.runs.iter().map(|r| f(r)).sum() }
    /// Side indices of the attacker and the defender.
    pub fn att(&self) -> usize { self.attacker.0 as usize }
    pub fn def(&self) -> usize { 1 - self.attacker.0 as usize }
    /// Run `f` once per validation (a table printed before the first band that needs it).
    pub fn once(&self, key: &'static str, f: impl FnOnce()) {
        if self.shown.borrow().contains(&key) { return }
        self.shown.borrow_mut().push(key);
        f();
    }
}

pub(crate) fn fail(msg: String) -> ! {
    eprintln!("validation bands: {msg}");
    std::process::exit(2)
}

fn band(b: &Band, st: &Stat, stats: bool) {
    let v = st.value();
    // (a band's `role`, when stated, before the source: `held-out`, `fitted`)
    let role = b.role.map_or(String::new(), |r| format!("{}  ", r.tag()));
    println!("  {:<46} {:8.2}   band {:>6.2}–{:<6.2} hint  {role}[{}]", b.label, v, b.lo, b.hi, b.source);
    if stats { println!("{STAT_PREFIX}{:?} {:?} {v:?} {} | {}", b.lo, b.hi, st.line(), b.label); }
}

/// Small-arms hits only: grenade fragments are not rounds (Stats::rounds has no grenade
/// count), so a man hit by a grenade would lower rounds per hit without a round fired.
pub(crate) fn sa_hits(r: &RunSummary) -> f64 { (0..2).map(|s| r.stats.hits[s][..6].iter().sum::<u64>()).sum::<u64>() as f64 }

/// Everything about the pack's validation data that can be checked before a run: the bands'
/// metrics (known, of the right scope) and their arguments, their scenarios (in `registry`),
/// and, only when a selected metric uses it, the `[oro_ph]` table (its bin width and its
/// length against the statistics' range bins). Returns the bands, the table's values (empty
/// when no metric uses it) and every problem found.
pub fn check(pack: &'static rb_data::Pack, registry: &[rb_sim::scenario::Scenario]) -> (Vec<Band>, Vec<f64>, Vec<String>) {
    use rb_sim::scenario::{Section, Status};
    let bands = match rb_data::bands::bands(pack) { Ok(b) => b, Err(e) => return (vec![], vec![], vec![e.to_string()]) };
    // Work-in-progress battles and drills can carry bands and limits before they join default
    // validation (a wip drill with bands is validated with RB_WIP=1, as `drills::registry` lists it).
    let known = |name| registry.iter().any(|sc| sc.name == name) || rb_sim::scenario::find(name).is_some_and(|sc|
        sc.pack == pack.id && sc.status == Status::Wip && !matches!(sc.section, Section::Cqb))
        // (a training drill may have bands and a run limit of its own: docs/20 §6, §14)
        || rb_sim::drills::registry().iter().any(|d| d.name == name && d.pack == pack.id);
    let mut errs = vec![];
    for b in &bands {
        match find_for(b) {
            None => errs.push(format!("{:?}: unknown metric {} for a band {}", b.label, b.metric, if b.scenario.is_some() { "of one scenario" } else { "over all scenarios" })),
            // (argument errors name the band themselves)
            Some(m) => if let Some(Err(e)) = m.args.map(|f| f(b)) { errs.push(e) },
        }
        if let Some(s) = b.scenario { if !known(s) { errs.push(format!("{:?}: no scenario {s} in the registry", b.label)) } }
    }
    match rb_data::bands::run_limits(pack) {
        Err(e) => errs.push(e.to_string()),
        Ok(ls) => for (s, _) in ls { if !known(s) { errs.push(format!("run_limit: no scenario {s} in the registry")) } },
    }
    if !bands.iter().any(|b| b.scenario.is_none() && find_for(b).is_some_and(|m| m.oro_ph)) { return (bands, vec![], errs) }
    let oro = (|| -> Result<Vec<f64>, String> {
        let (oro, oro_t) = rb_data::bands::reference(pack, "oro_ph").map_err(|e| e.to_string())?;
        let bin_yd = rb_data::read::num(oro_t, "bin_yd", "oro_ph").map_err(|e| e.to_string())?;
        if (bin_yd * 0.9144 - RANGE_BIN_M).abs() > 1e-9 { return Err(format!("oro_ph.bin_yd {bin_yd} is not the statistics' range bin ({RANGE_BIN_M} m)")) }
        // The ratio is taken per bin from the second (50 yd) on, against the statistics' bins.
        if !(2..=RANGE_BINS).contains(&oro.len()) { return Err(format!("oro_ph.values has {} bins; the statistics have {RANGE_BINS} (and the ratio needs at least 2)", oro.len())) }
        Ok(oro)
    })();
    match oro { Ok(o) => (bands, o, errs), Err(e) => { errs.push(e); (bands, vec![], errs) } }
}

/// `check`, the first problem as the error.
fn prepare(pack: &'static rb_data::Pack, registry: &[rb_sim::scenario::Scenario]) -> Result<(Vec<Band>, Vec<f64>), String> {
    let (bands, oro, errs) = check(pack, registry);
    match errs.into_iter().next() { Some(e) => Err(e), None => Ok((bands, oro)) }
}

/// Report raw contributions before any floor, complement or division. Quantile
/// observations stay in the pooled statistic, including their original precision.
fn seed_row(scenario: &str, seed: u64, st: &Stat, status: impl FnOnce(f64) -> &'static str) -> String {
    use crate::export::json_str;
    let counts = match st.fin {
        Fin::Mean | Fin::Ratio | Fin::RatioMax1 | Fin::OneMinusRatio =>
            format!("\"numerator\":{},\"denominator\":{}", st.sums[0], st.sums[1]),
        Fin::MeansRatio =>
            format!("\"numerator\":{},\"denominator\":{},\"runs\":{}", st.sums[0], st.sums[1], st.sums[2]),
        Fin::Quantile => format!("\"observations\":{}", st.sums.len()),
        Fin::PhMin | Fin::PhMax => unreachable!("pack-wide reference table"),
    };
    let value = st.value();
    let status = status(value);
    let value = if value.is_finite() { value.to_string() } else { "null".into() };
    format!("{{\"scenario\":{},\"seed\":{seed},\"value\":{value},\"status\":\"{status}\",{counts}}}", json_str(scenario))
}

/// Read ordinary summaries only when evidence was requested. Keep the original
/// full-context calculation authoritative. Some metrics use a fallback on an
/// empty sample or a floor on a pooled strength. Omit evidence if the seed
/// statistics cannot reconstruct this particular measurement.
fn summary_evidence(ctx: &Ctx, b: &Band, metric: &Metric, full: &Stat) -> Option<Vec<String>> {
    let scenario = b.scenario?;
    if ctx.runs.is_empty() { return None }
    let mut rows = Vec::with_capacity(ctx.runs.len());
    let mut sums = vec![0.; if full.fin == Fin::Quantile { 0 } else { full.sums.len() }];
    let mut observations = 0;
    for r in ctx.runs {
        let c = Ctx { runs: std::slice::from_ref(r), ..*ctx };
        let st = (metric.value)(&c, b);
        if st.fin != full.fin || st.consts != full.consts { return None }
        if st.fin == Fin::Quantile {
            observations += st.sums.len();
        } else {
            if st.sums.len() != sums.len() || !st.sums.iter().all(|x| x.is_finite()) { return None }
            for (sum, x) in sums.iter_mut().zip(&st.sums) { *sum += x; }
        }
        rows.push(seed_row(scenario, r.seed, &st, |v| if v.is_finite() { "observed" } else { "no_observation" }));
    }
    let matches = if full.fin == Fin::Quantile { observations == full.sums.len() }
        else { sums.iter().zip(&full.sums).all(|(a, b)| (a - b).abs() <= 1e-12 * b.abs().max(1.)) };
    matches.then_some(rows)
}

/// The event module alone consumes tracks and marks. Reduce them before
/// releasing each worker's run, then pool in registry and seed order. A zero
/// denominator in a seed can still come with a nonzero numerator.
#[derive(Default)]
struct Measurements {
    pooled: Option<Stat>,
    evidence: Vec<String>,
}

impl Measurements {
    fn add(&mut self, stat: Stat, evidence: Option<String>) {
        match &mut self.pooled {
            Some(total) => total.merge(&stat).expect("one metric per band"),
            None => self.pooled = Some(stat),
        }
        if let Some(row) = evidence { self.evidence.push(row); }
    }

    fn report(&self, i: usize, b: &Band, ctx: &Ctx, stats: bool) {
        use crate::export::json_str;
        let rows = if let Some(st) = &self.pooled {
            band(b, st, stats);
            if !stats { return }
            self.evidence.join(",")
        } else {
            let metric = find_for(b).expect("metric checked");
            let st = (metric.value)(ctx, b);
            band(b, &st, stats);
            if !stats { return }
            let Some(rows) = summary_evidence(ctx, b, metric, &st) else { return };
            rows.join(",")
        };
        println!("#evidence-json {{\"version\":1,\"band\":{i},\"metric\":{},\"label\":{},\"seeds\":[{rows}]}}",
            json_str(b.metric), json_str(b.label));
    }
}

fn report_experiment(o: &crate::Opts, sc: &rb_sim::scenario::Scenario, runs: &[RunSummary], reference: f64) {
    use crate::export::{json_str, options_json};
    let pack = rb_sim::pack::current().pack;
    let options = options_json(o, &crate::opts::experiment(o, sc, o.seed0), true);
    let rows: Vec<_> = runs.iter().map(|r| {
        let met = r.rec.end_met_s.map_or_else(|| "null".into(), |x| x.to_string());
        format!("{{\"seed\":{},\"ticks\":{},\"duration_s\":{},\"observation\":\"{}\",\"outcome\":\"{:?}\",\"end_rule\":{},\"end_met_s\":{met},\"deadline_rule\":{},\"run_on_cut\":{}}}",
            r.seed, r.ticks, r.duration_s, observation(r, Some(reference)), r.outcome, json_str(&r.rec.end_rule), r.rec.deadline_rule, r.rec.run_on_cut)
    }).collect();
    println!("#experiment-json {{\"version\":1,\"build\":{},\"pack\":{},\"pack_hash\":\"{}\",\"options\":{options},\"reference_limit_s\":{reference},\"seeds\":[{}]}}",
        json_str(crate::BUILD_ID), json_str(&pack.id), pack.hash_hex(), rows.join(","));
}

pub fn run(a: &crate::opts::Opts) {
    let pack = rb_sim::pack::current().pack;
    // The pack's own scenarios: each pack's bands are checked over its scenarios, in its own
    // process (`run_other_packs`).
    let mut registry: Vec<_> = rb_sim::scenario::registry().into_iter().filter(rb_sim::pack::in_use).collect();
    // (training drills with bands of their own are validated too, docs/20 §6; they stay out of
    // the pack-wide bands, which are over the battles and vignettes)
    let banded = rb_data::bands::bands(pack).unwrap_or_default();
    let drills: Vec<_> = rb_sim::drills::registry().into_iter().filter(rb_sim::pack::in_use).filter(|d| banded.iter().any(|b| b.scenario == Some(d.name))).collect();
    let drill_names: Vec<&str> = drills.iter().map(|d| d.name).collect();
    registry.extend(drills);
    let (bands, oro) = prepare(pack, &registry).unwrap_or_else(|e| fail(e));
    let stats = crate::opts::own_flag(a, "--stats").is_some();
    // `--only`: a crop of the pack to the scenarios under work. Their own bands are computed
    // from exactly the runs full validation gives them (same seeds); pack-wide bands need every
    // scenario and are skipped, not shown over a partial population.
    let only: Option<Vec<&str>> = crate::opts::own_flag(a, "--only").map(|s| s.split(',').map(str::trim).filter(|s| !s.is_empty()).collect());
    let registry: Vec<_> = match &only {
        None => registry,
        Some(names) => {
            for n in names { if !registry.iter().any(|sc| sc.name == *n) { fail(format!("--only: no scenario {n} in pack {} (choose the pack with --era)", pack.id)) } }
            registry.into_iter().filter(|sc| names.contains(&sc.name)).collect()
        }
    };

    // Run lengths: the pack's `[[run_limit]]` per scenario, unless `--limit` was given.
    let limits = rb_data::bands::run_limits(pack).unwrap_or_else(|e| fail(e.to_string()));
    let opts: Vec<_> = registry.iter().map(|sc| {
        let mut o = a.clone();
        o.scenario = sc.name.into();
        if let Some(limit) = pack_limit(a, &limits, sc.name) { o.cfg.time_limit_s = limit; }
        o
    }).collect();
    let plans: Vec<Vec<_>> = registry.iter().map(|sc| {
        let include_pack = only.is_none() && !drill_names.contains(&sc.name);
        bands.iter().enumerate().filter_map(|(i, b)| {
            if !b.scenario.map_or(include_pack, |name| name == sc.name) { return None }
            let m = find_for(b).expect("metric checked");
            events::METRICS.iter().any(|e| e.name == m.name && e.scope == m.scope).then_some((i, m))
        }).collect()
    }).collect();
    let batches = crate::pool::batch_many(&registry, &opts, |s, mut r| {
        let sc = &registry[s];
        let observations: Vec<_> = plans[s].iter().map(|&(i, m)| {
            let b = &bands[i];
            let attacker = if m.scope == Scope::All { rb_core::Side(0) } else { sc.attacker };
            let c = Ctx { runs: &[&r], attacker, oro: &oro, shown: &RefCell::new(vec![]) };
            let st = (m.value)(&c, b);
            let row = stats.then(|| seed_row(sc.name, r.seed, &st, |v| events::status(&c, b, &r, v)));
            (i, st, row)
        }).collect();
        r.rec = rb_sim::stats::record::Record {
            end_rule: r.rec.end_rule, end_met_s: r.rec.end_met_s,
            deadline_rule: r.rec.deadline_rule, run_on_cut: r.rec.run_on_cut, ..Default::default()
        };
        (r, observations)
    });
    let mut measurements: Vec<_> = bands.iter().map(|_| Measurements::default()).collect();
    let all: Vec<(&'static str, Vec<RunSummary>)> = registry.iter().zip(batches).map(|(sc, batch)| {
        let runs = batch.into_iter().map(|(r, observations)| {
            for (i, st, row) in observations { measurements[i].add(st, row); }
            r
        }).collect();
        (sc.name, runs)
    }).collect();
    let every: Vec<&RunSummary> = all.iter().filter(|x| !drill_names.contains(&x.0)).flat_map(|x| x.1.iter()).collect();
    match &only {
        None => println!("== validation over {} scenarios × {} runs", all.len(), a.runs),
        Some(_) => println!("== validation over {} of the pack's scenarios × {} runs (--only: pack-wide bands skipped)", all.len(), a.runs),
    }

    println!("  Reference bands are hints for review. Non-success counts include timeouts and inactivity.");
    let shown = RefCell::new(vec![]);
    let ctx = Ctx { runs: &every, attacker: rb_core::Side(0), oro: &oro, shown: &shown };
    for (i, b) in bands.iter().enumerate().filter(|(_, b)| b.scenario.is_none() && only.is_none()) {
        measurements[i].report(i, b, &ctx, stats);
    }
    // The men behind the agent bands, and those in neither (bullet and fragment wounds both).
    let count = |f: &dyn Fn(&RunSummary) -> u32| -> f64 { every.iter().map(|r| f(r) as f64).sum() };
    let hit: f64 = every.iter().map(|r| r.men_hit as f64).sum();
    let killed: f64 = every.iter().map(|r| r.men_hit_killed as f64).sum();
    let (bh, bk, gh, gk) = (count(&|r| r.bullet_only_hit), count(&|r| r.bullet_only_killed), count(&|r| r.frag_only_hit), count(&|r| r.frag_only_killed));
    let (fh, fk) = (count(&|r| r.frag_hit), count(&|r| r.frag_hit_killed));
    println!("  killed / men hit, all men                         {:4.2}   ({} of {} men)", killed / hit.max(1.0), killed, hit);
    println!("  killed / men hit, bullet wounds only              {:4.2}   ({} of {} men)", bk / bh.max(1.0), bk, bh);
    println!("  killed / men hit, fragment wounds only            {:4.2}   ({} of {} men)", gk / gh.max(1.0), gk, gh);
    println!("  killed / men hit, bullet and fragment wounds      {:4.2}   ({} of {} men)", (fk - gk) / (fh - gh).max(1.0), fk - gk, fh - gh);

    for ((name, rs), (sc, o)) in all.iter().zip(registry.iter().zip(&opts)) {
        let runs: Vec<&RunSummary> = rs.iter().collect();
        let c = Ctx { runs: &runs, attacker: sc.attacker, oro: &oro, shown: &shown };
        let (att_win, att_loss, def_loss) = (battle::attacker_wins(&c), battle::incapacitated(&c, c.att()), battle::incapacitated(&c, c.def()));
        let hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
        let near = hr.iter().filter(|&&x| x < 183.0).count() as f64 / hr.len().max(1) as f64;
        let rph = rs.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum::<f64>() / rs.iter().map(sa_hits).sum::<f64>().max(1.0);
        println!("  {:<14} attacker success {:5.1}%  attacker incap {:5.1}  defender incap {:5.1}  ratio {:5.1}   hits<183m {:4.2} ({} hits)  rounds/hit {:5.0}", name, 100.0 * att_win, att_loss, def_loss, att_loss / def_loss.max(0.1), near, hr.len(), rph);
        let reference = limits.iter().find(|l| l.0 == *name).map(|l| l.1)
            .unwrap_or_else(|| rb_sim::scenario::ScenarioConfig::default().time_limit_s);
        let mut stops = std::collections::BTreeMap::new();
        for r in rs {
            *stops.entry((observation(r, Some(reference)), &r.rec.end_rule)).or_insert(0) += 1;
        }
        let counts = stops.iter().map(|((kind, rule), n)| format!("{kind} ({rule}) × {n}")).collect::<Vec<_>>();
        println!("  window {name} · limit {} s · reference {reference} s · {}", o.cfg.time_limit_s, counts.join(", "));
        if stats { report_experiment(o, sc, rs, reference); }
        for (i, b) in bands.iter().enumerate().filter(|(_, b)| b.scenario == Some(name)) {
            measurements[i].report(i, b, &c, stats);
        }
    }
}

/// Only an omitted CLI limit allows a validation pack to replace the configured value.
fn pack_limit(a: &crate::Opts, limits: &[(&str, f64)], name: &str) -> Option<f64> {
    if a.explicit_limit { return None }
    limits.iter().find(|l| l.0 == name).map(|l| l.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_without_a_denominator_still_contributes_to_the_pooled_count() {
        let mut m = Measurements::default();
        m.add(Stat::new(Fin::Mean, vec![2., 0.]), None);
        m.add(Stat::new(Fin::Mean, vec![1., 4.]), None);
        assert_eq!(m.pooled.unwrap().value(), 0.75);
    }

    #[test]
    fn explicit_limit_overrides_validation_even_at_default() {
        let limits = rb_data::bands::run_limits(rb_data::builtin("1973").unwrap()).unwrap();
        for limit in [None, Some(1799), Some(1800), Some(1801)] {
            let args = limit.map_or_else(Vec::new, |l| vec!["--limit".into(), l.to_string()]);
            let a = crate::opts::parse(&args).0;
            let seconds = pack_limit(&a, &limits, "valley-of-tears").unwrap_or(a.cfg.time_limit_s);
            assert_eq!(seconds, limit.unwrap_or(720) as f64);
        }
    }

    /// The 1944 pack's files, with `validation.toml` replaced.
    fn pack_with_validation(validation: &str) -> &'static rb_data::Pack {
        fn walk(dir: &std::path::Path, rel: &str, out: &mut Vec<(String, String)>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let e = e.unwrap();
                let name = format!("{rel}{}", e.file_name().to_string_lossy());
                if e.file_type().unwrap().is_dir() { walk(&e.path(), &format!("{name}/"), out) } else if name.ends_with(".toml") { out.push((name, std::fs::read_to_string(e.path()).unwrap())) }
            }
        }
        let mut files = vec![];
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/eras/1944"), "", &mut files);
        for f in files.iter_mut().filter(|f| f.0 == "validation.toml") { f.1 = validation.to_string(); }
        let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        Box::leak(Box::new(rb_data::Pack::from_files(&refs).unwrap()))
    }

    const ONE_BAND: &str = "[[band]]\nmetric = \"attacker_wins\"\nscenario = \"hedgerow\"\nlabel = \"hedgerow attacker wins\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n";
    const PH_BAND: &str = "[[band]]\nmetric = \"rifle_ph_ratio_lowest\"\nlabel = \"lowest\"\nlo = 15.0\nhi = 100.0\nsource = \"test\"\ngrade = \"T\"\n";

    /// A pack with one outcome band and no reference table passes the checks; the table is
    /// asked for only when a selected metric uses it, and then checked against the bins.
    #[test]
    fn oro_ph_only_when_used() {
        let reg = rb_sim::scenario::registry();
        let (bands, oro) = prepare(pack_with_validation(ONE_BAND), &reg).unwrap();
        assert_eq!(bands.len(), 1);
        assert!(oro.is_empty());
        let e = prepare(pack_with_validation(PH_BAND), &reg).unwrap_err();
        assert!(e.contains("oro_ph"), "{e}");
        let long = format!("{PH_BAND}\n[oro_ph]\nbin_yd = 50.0\nvalues = [{}]\nsource = \"test\"\ngrade = \"T\"\n", vec!["0.5"; RANGE_BINS + 1].join(", "));
        let e = prepare(pack_with_validation(&long), &reg).unwrap_err();
        assert!(e.contains("bins"), "{e}");
        let (_, oro) = prepare(rb_data::builtin("1944").unwrap(), &reg).unwrap();
        assert!(!oro.is_empty() && oro.len() <= RANGE_BINS);
    }

    /// Metric names are unique across the modules, for each scope.
    #[test]
    fn metric_names_unique() {
        let names: Vec<(&str, Scope)> = metrics().map(|m| (m.name, m.scope)).collect();
        for n in &names { assert_eq!(names.iter().filter(|x| *x == n).count(), 1, "metric {n:?} defined twice"); }
    }

    /// A band names a metric of its scope, with its arguments: every problem is reported.
    #[test]
    fn band_problems_reported() {
        let reg = rb_sim::scenario::registry();
        let bad = "[[band]]\nmetric = \"no_such_metric\"\nlabel = \"a\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n\
            [[band]]\nmetric = \"attacker_wins\"\nlabel = \"b\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n\
            [[band]]\nmetric = \"survivor_wound_share\"\nregions = [\"tail\"]\nlabel = \"c\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n\
            [[band]]\nmetric = \"attacker_wins\"\nscenario = \"nowhere\"\nlabel = \"d\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n";
        let (_, _, errs) = check(pack_with_validation(bad), &reg);
        assert_eq!(errs.len(), 4, "{errs:?}");
        assert!(errs[0].contains("unknown metric no_such_metric"), "{errs:?}");
        assert!(errs[1].contains("unknown metric attacker_wins for a band over all scenarios"), "{errs:?}");
        assert!(errs[2].contains("unknown region tail"), "{errs:?}");
        assert!(errs[3].contains("no scenario nowhere"), "{errs:?}");
    }

    /// Stored per-seed runs, uneven (a few runs carry most of the hits), partitioned two ways
    /// into chunks: every band's metric's pooled chunk stats give the value over all the runs, as a
    /// full validation computes it, including quantiles over chunks with uneven sample counts.
    #[test]
    fn chunks_pool_to_full_value() {
        use rb_sim::stats::{Outcome, SideSummary, Stats};
        let run = |i: u64| {
            let side = |k: u64| SideSummary { strength: 12, killed: (k % 3) as usize, wounded: (k % 4) as usize, incapacitated: (k % 5) as usize, rounds: 40 + 97 * (k % 7), surrendered: (k % 2) as usize, ..Default::default() };
            let mut stats = Stats::default();
            for k in 0..6 { stats.hits[(i % 2) as usize][k] = (i * (k as u64 + 1)) % 5; }
            for k in 0..2 { for b in 0..RANGE_BINS { stats.range_rounds[k][b] = 10 + (i * 7 + b as u64 * 3) % 50; stats.range_hits[k][b] = if i % 4 == 0 { (i + b as u64) % 6 } else { 0 }; } }
            stats.hit_ranges = (0..i % 5).map(|k| 40.0 * k as f64 + i as f64).collect();
            let (hit, killed) = if i % 5 == 0 { (9, 1) } else { ((i % 2) as u32, (i % 2) as u32) };
            let mut vehicles = rb_sim::stats::VehicleSummary::default();
            vehicles.gun_perforation_ranges[1] = (0..(i - 1) % 5).map(|k| 100.0 * k as f64 + 10.0 * i as f64).collect();
            rb_sim::stats::RunSummary { seed: i, outcome: [Outcome::AttackerTookObjective, Outcome::DefenderHeld, Outcome::Withdrew, Outcome::DefenderBroken][(i % 4) as usize],
                duration_s: 600.0, sides: [side(i), side(i + 2)], stats, cpu_s: 0.0, ticks: 0, men_hit: hit, men_hit_killed: killed, frag_hit: (i % 3) as u32, frag_hit_killed: (i % 2) as u32,
                bullet_only_hit: hit, bullet_only_killed: killed, frag_only_hit: (i % 3) as u32, frag_only_killed: (i % 6 == 0) as u32,
                survivor_wound_regions: std::array::from_fn(|k| ((i + k as u64) % 4) as u32), arrival_t: None, element_man_s: 0.0, refined: Default::default(), vehicles, eng: Default::default(), rec: Default::default() }
        };
        let runs: Vec<_> = (1..=30).map(run).collect();
        let all: Vec<&_> = runs.iter().collect();
        let shown = RefCell::new(vec![]);
        // every band of every built-in pack
        let mut checked = std::collections::BTreeSet::new();
        for id in rb_data::BUILTIN {
            let (bands, oro) = prepare(rb_data::builtin(id).unwrap(), &rb_sim::scenario::registry()).unwrap();
            let stat = |rs: &[&rb_sim::stats::RunSummary], b: &Band| (find_for(b).unwrap().value)(&Ctx { runs: rs, attacker: rb_core::Side(0), oro: &oro, shown: &shown }, b);
            for b in &bands {
                let full = stat(&all, b).value();
                for cuts in [vec![6, 12, 18, 24], vec![1, 11, 29]] {
                    let mut parts = vec![];
                    let mut at = 0;
                    for &c in cuts.iter().chain(std::iter::once(&runs.len())) { parts.push(all[at..c].to_vec()); at = c; }
                    let stats: Vec<Stat> = parts.iter().map(|p| stat(p, b)).collect();
                    let pooled = stats[1..].iter().try_fold(stats[0].clone(), |a, s| a.pool(s)).unwrap().value();
                    assert!(pooled == full || (pooled - full).abs() <= 1e-12 * full.abs() || (pooled.is_nan() && full.is_nan()), "{id} {}: pooled {pooled} vs full {full}", b.label);
                    let back = Stat::parse(&stats[0].line()).unwrap();
                    assert!(back == stats[0], "{id} {}: {:?} vs {:?}", b.label, back, stats[0]);
                }
                checked.insert(b.metric);
            }
        }
        assert!(checked.len() >= 20 && checked.contains("rifle_ph_ratio_lowest") && checked.contains("kw_loss_ratio"), "{checked:?}");
        // the trap: chunk values averaged differ from the pooled value
        let m = find("killed_per_man_hit").unwrap();
        let b = &prepare(rb_data::builtin("1944").unwrap(), &rb_sim::scenario::registry()).unwrap().0[0];
        let chunk = |r: std::ops::Range<usize>| (m.value)(&Ctx { runs: &all[r], attacker: rb_core::Side(0), oro: &[], shown: &shown }, b);
        let (x, y) = (chunk(0..4), chunk(4..10)); // 2 of 2, 4 of 20
        assert!(((x.value() + y.value()) / 2.0 - x.pool(&y).unwrap().value()).abs() > 0.05);
    }
}
