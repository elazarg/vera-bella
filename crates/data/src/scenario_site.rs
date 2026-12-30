//! The same scenario supplies the simulator, the atlas and the gallery.
use crate::{err, read, Result, Table};

fn calendar(date: u64) -> bool {
    let (year, month, day) = (date / 10000, date / 100 % 100, date % 100);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        2 => if leap { 29 } else { 28 },
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    (1..=9999).contains(&year) && (1..=last).contains(&day)
}

pub(super) fn validate(t: &Table) -> Result<()> {
    if t.get("site").is_none() { return Ok(()); }
    let site = read::table(t, "site", "scenario")?;
    read::only(site, &["date", "lat", "lon", "name", "region", "campaign", "source", "scope"], "site")?;
    if !calendar(read::int(site, "date", "site")?) {
        return err("site.date: expected a calendar date as YYYYMMDD");
    }
    for (key, bound) in [("lat", 90.0), ("lon", 180.0)] {
        if !(-bound..=bound).contains(&read::num(site, key, "site")?) {
            return err(format!("site.{key}: outside ±{bound} degrees"));
        }
    }
    for key in ["name", "region", "campaign", "source", "scope"] {
        let text = read::string(site, key, "site")?.trim();
        if text.is_empty() { return err(format!("site.{key}: missing text")); }
        if key == "source" && !(text.starts_with("https://") && text.len() > 8 && !text.contains(char::is_whitespace)) {
            return err("site.source: expected an HTTPS link");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_is_optional_and_checked() {
        let annotation = r#"[site]
date = 19440229
lat = 50.5
lon = -0.1
name = "Village"
region = "County"
campaign = "Winter"
source = "https://example.org/1"
scope = "The northern approach"
"#;
        let check = |s: &str| validate(&crate::toml::parse(s).unwrap());
        assert!(check("").is_ok());
        assert!(check(annotation).is_ok());
        for (old, new) in [("1944","1900"), ("0229","1131"), ("50.5","91"), ("-0.1","-181"),
                           ("Village"," "), ("https://","file://"), ("scope","scopes")] {
            assert!(check(&annotation.replace(old, new)).is_err(), "{old}");
        }
    }
}
