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
    /// The whole entry, for metric arguments.
    pub args: &'static Table,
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
}
