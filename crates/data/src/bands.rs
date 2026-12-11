//! Validation bands of a pack (`[[band]]` in validation.toml, docs/06 §3.7). The metric is an
//! id into the harness's registry of metric functions; the band, its source and any arguments
//! of the metric are data.
use crate::read;
use crate::{err, Error, Grade, Pack, Result, Table};

#[derive(Clone, Debug)]
pub struct Band {
    pub metric: &'static str,
    /// As printed by `rb validate`.
    pub label: &'static str,
    pub lo: f64,
    pub hi: f64,
    pub source: &'static str,
    pub grade: Grade,
    /// The scenario the band applies to; None for a band over all scenarios.
    pub scenario: Option<&'static str>,
    /// How the band has been used (`role`, optional): `HeldOut`, set blind from a source with
    /// nothing tuned against it; `Fitted`, a parameter was chosen with this band's value in view
    /// (the ledger, docs/28, or the band's comment says so); `None`, not stated (docs/38 §12).
    pub role: Option<Role>,
    /// The whole entry, for metric arguments.
    pub args: &'static Table,
}

/// How a band has been used (its `role`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { HeldOut, Fitted }

impl Role {
    /// The key's value in validation.toml (`held_out`, `fitted`).
    pub fn name(self) -> &'static str { match self { Role::HeldOut => "held_out", Role::Fitted => "fitted" } }
    /// As `rb validate` prints it after the band's status (`held-out`, `fitted`).
    pub fn tag(self) -> &'static str { match self { Role::HeldOut => "held-out", Role::Fitted => "fitted" } }
    fn parse(s: &str, ctx: &str) -> Result<Role> {
        match s { "held_out" => Ok(Role::HeldOut), "fitted" => Ok(Role::Fitted), _ => err(format!("{ctx}.role: {s:?} is not one of held_out, fitted")) }
    }
}

impl Band {
    /// A numeric argument of the metric.
    pub fn num(&self, key: &str) -> Result<f64> { read::num(self.args, key, &format!("band {:?}", self.label)) }
    /// A list-of-strings argument of the metric.
    pub fn strings(&self, key: &str) -> Result<Vec<&'static str>> {
        let ctx = format!("band {:?}", self.label);
        read::array(self.args, key, &ctx)?.iter().map(|v| v.as_str().ok_or_else(|| Error(format!("{ctx}.{key}: expected strings")))).collect()
    }
}

pub fn bands(pack: &'static Pack) -> Result<Vec<Band>> {
    let Some(v) = pack.root.get("band") else { return Ok(vec![]) };
    let Some(a) = v.as_array() else { return err("band: expected [[band]] tables") };
    a.iter().enumerate().map(|(i, v)| {
        let t = v.as_table().ok_or_else(|| Error(format!("band[{i}]: expected a table")))?;
        let ctx = format!("band[{i}]");
        let lo = read::num(t, "lo", &ctx)?;
        let hi = read::num(t, "hi", &ctx)?;
        if lo > hi { return err(format!("{ctx}: lo above hi")) }
        Ok(Band {
            metric: read::string(t, "metric", &ctx)?,
            label: read::string(t, "label", &ctx)?,
            lo, hi,
            source: read::string(t, "source", &ctx)?,
            grade: read::grade(read::string(t, "grade", &ctx)?, &ctx)?,
            scenario: t.get("scenario").map(|_| read::string(t, "scenario", &ctx)).transpose()?,
            role: t.get("role").map(|_| read::string(t, "role", &ctx).and_then(|r| Role::parse(r, &ctx))).transpose()?,
            args: t,
        })
    }).collect()
}

/// Validation run lengths that differ from the default: `[[run_limit]]` entries of
/// validation.toml (`scenario`, `limit_s`, `source`), as (scenario, seconds). A band is
/// defined for the run length its scenario is validated at.
pub fn run_limits(pack: &'static Pack) -> Result<Vec<(&'static str, f64)>> {
    let Some(v) = pack.root.get("run_limit") else { return Ok(vec![]) };
    let Some(a) = v.as_array() else { return err("run_limit: expected [[run_limit]] tables") };
    a.iter().enumerate().map(|(i, v)| {
        let t = v.as_table().ok_or_else(|| Error(format!("run_limit[{i}]: expected a table")))?;
        let ctx = format!("run_limit[{i}]");
        read::only(t, &["scenario", "limit_s", "source"], &ctx)?;
        read::string(t, "source", &ctx)?;
        let s = read::num(t, "limit_s", &ctx)?;
        if s <= 0.0 { return err(format!("{ctx}.limit_s: must be positive")) }
        Ok((read::string(t, "scenario", &ctx)?, s))
    }).collect()
}

/// A reference table of a pack's validation data, e.g. `[oro_ph]`: its `values` with the
/// table for the rest (bin width, source).
pub fn reference(pack: &'static Pack, key: &str) -> Result<(Vec<f64>, &'static Table)> {
    let t = pack.table(key).ok_or_else(|| Error(format!("no [{key}] table")))?;
    read::string(t, "source", key)?;
    read::grade(read::string(t, "grade", key)?, key)?;
    let v = read::array(t, "values", key)?.iter().map(|x| read::num_of(x, key)).collect::<Result<_>>()?;
    Ok((v, t))
}

#[cfg(test)]
mod tests {
    #[test]
    fn builtin_bands() {
        let p = crate::builtin("1944").unwrap();
        let b = super::bands(p).unwrap();
        assert!(b.iter().any(|b| b.scenario == Some("brecourt")));
        assert_eq!(super::reference(p, "oro_ph").unwrap().0.len(), 8);
    }

    /// `role` is optional; absent it is None, and only `held_out` and `fitted` are accepted.
    #[test]
    fn band_role() {
        let band = |extra: &str| format!("[[band]]\nmetric = \"attacker_wins\"\nscenario = \"hedgerow\"\nlabel = \"x\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n{extra}");
        let pack = |v: String| -> &'static crate::Pack { Box::leak(Box::new(crate::Pack::from_files(&[("pack.toml", "id = \"t\"\ntitle = \"t\"\n"), ("validation.toml", Box::leak(v.into_boxed_str()))]).unwrap())) };
        assert_eq!(super::bands(pack(band(""))).unwrap()[0].role, None);
        assert_eq!(super::bands(pack(band("role = \"held_out\"\n"))).unwrap()[0].role, Some(super::Role::HeldOut));
        assert_eq!(super::bands(pack(band("role = \"fitted\"\n"))).unwrap()[0].role, Some(super::Role::Fitted));
        assert!(super::bands(pack(band("role = \"tuned\"\n"))).is_err());
    }
}
