//! `rb validate`: engagement-level checks against docs/03-sources-and-vignettes.md section 4.
//! The bands (limits, labels, sources, metric arguments) are the era pack's
//! (`validation.toml`, docs/06 §3.7 and step 6); the metrics are computed here, a registry of
//! named functions over run summaries: each module of `validate/` lists its own
//! (`pub const METRICS: &[Metric]`), and [`MODULES`] lists the modules. Adding a metric is one
//! entry in the module it belongs to; a new module is one line in [`MODULES`]. Band metric
//! names, scopes and arguments are checked against the registry before any run ([`check`],
//! also `rb check-pack`).
use rb_data::bands::Band;
use rb_sim::stats::{RunSummary, RANGE_BINS, RANGE_BIN_M};
use std::cell::RefCell;

pub mod battle;
pub mod lethality;
pub mod line;
pub mod ph;

/// The metric modules, in report order.
pub const MODULES: &[&[Metric]] = &[lethality::METRICS, ph::METRICS, battle::METRICS, line::METRICS];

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
    /// The value over `Ctx::runs`.
    pub value: fn(&Ctx, &Band) -> f64,
}

/// Every metric of every module.
pub fn metrics() -> impl Iterator<Item = &'static Metric> { MODULES.iter().flat_map(|m| m.iter()) }

/// The metric `name`.
pub fn find(name: &str) -> Option<&'static Metric> { metrics().find(|m| m.name == name) }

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

fn band(b: &Band, v: f64) {
    println!("  {:<46} {:8.2}   band {:>6.2}–{:<6.2} {}  [{}]", b.label, v, b.lo, b.hi, if (b.lo..=b.hi).contains(&v) { "ok  " } else { "MISS" }, b.source);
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
    let bands = match rb_data::bands::bands(pack) { Ok(b) => b, Err(e) => return (vec![], vec![], vec![e.to_string()]) };
    let mut errs = vec![];
    for b in &bands {
        let scope = if b.scenario.is_some() { Scope::Scenario } else { Scope::All };
        match find(b.metric).filter(|m| m.scope == scope) {
            None => errs.push(format!("{:?}: unknown metric {} for a band {}", b.label, b.metric, if b.scenario.is_some() { "of one scenario" } else { "over all scenarios" })),
            // (argument errors name the band themselves)
            Some(m) => if let Some(Err(e)) = m.args.map(|f| f(b)) { errs.push(e) },
        }
        if let Some(s) = b.scenario { if !registry.iter().any(|sc| sc.name == s) { errs.push(format!("{:?}: no scenario {s} in the registry", b.label)) } }
    }
    if !bands.iter().any(|b| b.scenario.is_none() && find(b.metric).is_some_and(|m| m.oro_ph)) { return (bands, vec![], errs) }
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

pub fn run(a: &crate::opts::Opts) {
    let pack = rb_sim::pack::current().pack;
    // The pack's own scenarios: each pack's bands are checked over its scenarios, in its own
    // process (`run_other_packs`).
    let registry: Vec<_> = rb_sim::scenario::registry().into_iter().filter(rb_sim::pack::in_use).collect();
    let (bands, oro) = prepare(pack, &registry).unwrap_or_else(|e| fail(e));

    let all: Vec<(&'static str, Vec<RunSummary>)> = registry.iter().map(|sc| sc.name).zip(crate::pool::batch_many(a, &registry)).collect();
    let every: Vec<&RunSummary> = all.iter().flat_map(|x| x.1.iter()).collect();
    println!("== validation over {} scenarios × {} runs", all.len(), a.runs);

    let shown = RefCell::new(vec![]);
    let ctx = Ctx { runs: &every, attacker: rb_core::Side(0), oro: &oro, shown: &shown };
    for b in bands.iter().filter(|b| b.scenario.is_none()) {
        let m = find(b.metric).expect("metric checked");
        band(b, (m.value)(&ctx, b));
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

    for (name, rs) in &all {
        let sc = rb_sim::scenario::find(name).unwrap();
        let runs: Vec<&RunSummary> = rs.iter().collect();
        let c = Ctx { runs: &runs, attacker: sc.attacker, oro: &oro, shown: &shown };
        let (att_win, att_loss, def_loss) = (battle::attacker_wins(&c), battle::incapacitated(&c, c.att()), battle::incapacitated(&c, c.def()));
        let hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
        let near = hr.iter().filter(|&&x| x < 183.0).count() as f64 / hr.len().max(1) as f64;
        let rph = rs.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum::<f64>() / rs.iter().map(sa_hits).sum::<f64>().max(1.0);
        println!("  {:<14} attacker success {:5.1}%  attacker incap {:5.1}  defender incap {:5.1}  ratio {:5.1}   hits<183m {:4.2} ({} hits)  rounds/hit {:5.0}", name, 100.0 * att_win, att_loss, def_loss, att_loss / def_loss.max(0.1), near, hr.len(), rph);
        for b in bands.iter().filter(|b| b.scenario == Some(name)) {
            let m = find(b.metric).expect("metric checked");
            band(b, (m.value)(&c, b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Metric names are unique across the modules.
    #[test]
    fn metric_names_unique() {
        let names: Vec<&str> = metrics().map(|m| m.name).collect();
        for n in &names { assert_eq!(names.iter().filter(|x| *x == n).count(), 1, "metric {n} defined twice"); }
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
}
