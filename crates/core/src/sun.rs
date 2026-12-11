//! The sun as a located, timed thing (docs/11 `sun`): where it stands in the sky at a place and
//! time, by the NOAA solar position algorithm (the NOAA Global Monitoring Laboratory's solar
//! calculator and spreadsheets, after Meeus, *Astronomical Algorithms*, 1991; accurate to
//! ~0.01° in elevation for dates between 1800 and 2100 — far finer than anything here needs).
//! Pure f64, no state: the same place and time give the same position on every run.
use crate::{Time, V3};

/// The sun of a scenario: the place (latitude, longitude, degrees; north and east positive),
/// the Julian day (UT) at the scenario's t = 0, and the map bearing of true north (degrees,
/// clockwise from map +y; 0: map +y is north and map +x east).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub jd0: f64,
    pub north_deg: f64,
}

/// The sun at one time: true azimuth (degrees clockwise from true north), elevation above the
/// horizon with atmospheric refraction (degrees), the bearing on the map (degrees clockwise
/// from map +y) and the unit vector toward the sun in the map frame (z up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPos {
    pub az_deg: f64,
    pub el_deg: f64,
    pub map_bearing_deg: f64,
    pub dir: V3,
}

/// Julian day (UT) of a Gregorian calendar date at `hours_ut` hours (Meeus, ch. 7).
pub fn julian_day(year: i32, month: u32, day: u32, hours_ut: f64) -> f64 {
    let (y, m) = if month <= 2 { (year as f64 - 1.0, month as f64 + 12.0) } else { (year as f64, month as f64) };
    let a = (y / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + day as f64 + b - 1524.5 + hours_ut / 24.0
}

impl Sun {
    /// The sun at a place whose t = 0 is the local clock time `local_h` (hours after
    /// midnight) of the date, the clock being `utc_offset_h` ahead of UT.
    pub fn new(lat_deg: f64, lon_deg: f64, year: i32, month: u32, day: u32, local_h: f64, utc_offset_h: f64, north_deg: f64) -> Sun {
        Sun { lat_deg, lon_deg, jd0: julian_day(year, month, day, local_h - utc_offset_h), north_deg }
    }

    /// Position at scenario time `t`, s.
    pub fn at(&self, t: Time) -> SunPos {
        let (az_deg, el_deg) = solar_position(self.jd0 + t / 86_400.0, self.lat_deg, self.lon_deg);
        let b = (az_deg + self.north_deg).rem_euclid(360.0);
        let (br, er) = (b.to_radians(), el_deg.to_radians());
        let ce = er.cos();
        SunPos { az_deg, el_deg, map_bearing_deg: b, dir: V3::new(ce * br.sin(), ce * br.cos(), er.sin()) }
    }
}

/// Equation of time (minutes) and declination (degrees) at Julian day `jd` (UT) (NOAA).
pub fn eqtime_decl(jd: f64) -> (f64, f64) {
    let jc = (jd - 2_451_545.0) / 36_525.0;
    let l0 = (280.46646 + jc * (36_000.76983 + jc * 0.000_303_2)).rem_euclid(360.0);
    let m = 357.52911 + jc * (35_999.05029 - 0.000_153_7 * jc);
    let e = 0.016_708_634 - jc * (0.000_042_037 + 0.000_000_126_7 * jc);
    let mr = m.to_radians();
    let c = mr.sin() * (1.914_602 - jc * (0.004_817 + 0.000_014 * jc)) + (2.0 * mr).sin() * (0.019_993 - 0.000_101 * jc) + (3.0 * mr).sin() * 0.000_289;
    let true_long = l0 + c;
    let omega = (125.04 - 1934.136 * jc).to_radians();
    let app_long = true_long - 0.005_69 - 0.004_78 * omega.sin();
    let mean_obliq = 23.0 + (26.0 + (21.448 - jc * (46.815 + jc * (0.000_59 - jc * 0.001_813))) / 60.0) / 60.0;
    let obliq = (mean_obliq + 0.002_56 * omega.cos()).to_radians();
    let decl = (obliq.sin() * app_long.to_radians().sin()).asin().to_degrees();
    let y = (obliq / 2.0).tan().powi(2);
    let l0r = l0.to_radians();
    let eqt = 4.0 * (y * (2.0 * l0r).sin() - 2.0 * e * mr.sin() + 4.0 * e * y * mr.sin() * (2.0 * l0r).cos()
        - 0.5 * y * y * (4.0 * l0r).sin() - 1.25 * e * e * (2.0 * mr).sin()).to_degrees();
    (eqt, decl)
}

/// Solar azimuth (degrees clockwise from true north) and refraction-corrected elevation
/// (degrees) at Julian day `jd` (UT) seen from (`lat_deg`, `lon_deg`) (NOAA).
pub fn solar_position(jd: f64, lat_deg: f64, lon_deg: f64) -> (f64, f64) {
    let (eqt, decl) = eqtime_decl(jd);
    // Minutes of UT into the day (Julian days begin at noon).
    let ut_min = ((jd + 0.5).fract()) * 1440.0;
    let tst = (ut_min + eqt + 4.0 * lon_deg).rem_euclid(1440.0);
    let ha = if tst / 4.0 < 0.0 { tst / 4.0 + 180.0 } else { tst / 4.0 - 180.0 };
    let (lat, dec, har) = (lat_deg.to_radians(), decl.to_radians(), ha.to_radians());
    let cz = (lat.sin() * dec.sin() + lat.cos() * dec.cos() * har.cos()).clamp(-1.0, 1.0);
    let zen = cz.acos();
    let el = 90.0 - zen.to_degrees();
    // Atmospheric refraction (NOAA's approximation), degrees.
    let refr = if el > 85.0 { 0.0 } else {
        let te = el.to_radians().tan();
        (if el > 5.0 { 58.1 / te - 0.07 / te.powi(3) + 0.000_086 / te.powi(5) }
        else if el > -0.575 { 1735.0 + el * (-518.2 + el * (103.4 + el * (-12.79 + el * 0.711))) }
        else { -20.772 / te }) / 3600.0
    };
    let den = lat.cos() * zen.sin();
    let az = if den.abs() < 1e-12 { if lat_deg >= 0.0 { 180.0 } else { 0.0 } } else {
        let a = ((lat.sin() * cz - dec.sin()) / den).clamp(-1.0, 1.0).acos().to_degrees();
        if ha > 0.0 { (a + 180.0).rem_euclid(360.0) } else { (540.0 - a).rem_euclid(360.0) }
    };
    (az, el + refr)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Meeus's example 7.a: 1957 October 4.81 is JD 2436116.31.
    #[test]
    fn julian_day_meeus() {
        assert!((julian_day(1957, 10, 4, 0.81 * 24.0) - 2_436_116.31).abs() < 1e-6);
        assert!((julian_day(2000, 1, 1, 12.0) - 2_451_545.0).abs() < 1e-9);
    }

    /// Textbook values: the declination at the June solstice ~+23.44°, at the March equinox ~0;
    /// the equation of time near its extremes (~-14.2 min about 11 February, ~+16.4 min about
    /// 3 November).
    #[test]
    fn declination_and_equation_of_time() {
        let (_, d) = eqtime_decl(julian_day(2010, 6, 21, 12.0));
        assert!((d - 23.44).abs() < 0.03, "{d}");
        let (_, d) = eqtime_decl(julian_day(2023, 3, 20, 21.4));
        assert!(d.abs() < 0.02, "{d}");
        let (e, _) = eqtime_decl(julian_day(2021, 2, 11, 12.0));
        assert!((e + 14.2).abs() < 0.2, "{e}");
        let (e, _) = eqtime_decl(julian_day(2021, 11, 3, 12.0));
        assert!((e - 16.4).abs() < 0.2, "{e}");
    }

    /// NOAA calculator's default case (Boulder-like site 40° N 105° W, UTC-6, 21 June 2010):
    /// solar noon at ~13:01:40 local, the sun due south at 90 - 40 + 23.44 = 73.44° (plus
    /// ~0.005° refraction); at local midnight it is far below the horizon in the north.
    #[test]
    fn noaa_boulder_solstice() {
        let s = Sun::new(40.0, -105.0, 2010, 6, 21, 13.0 + 1.67 / 60.0, -6.0, 0.0);
        let p = s.at(0.0);
        assert!((p.el_deg - 73.44).abs() < 0.05, "{p:?}");
        assert!((p.az_deg - 180.0).abs() < 1.0, "{p:?}");
        // Morning sun is in the east (az < 180), afternoon in the west.
        assert!(s.at(-3.0 * 3600.0).az_deg < 150.0 && s.at(3.0 * 3600.0).az_deg > 210.0);
        let n = s.at(11.0 * 3600.0);
        assert!(n.el_deg < -20.0 && (n.az_deg < 30.0 || n.az_deg > 330.0), "{n:?}");
    }

    /// The Golan, 9 October 1973, 13:00 Israel time (UTC+2), 33.16° N 35.79° E: solar noon
    /// ~11:24 (the meridian 5.8° east of the zone's 30°, equation of time ~+12.8 min), so at
    /// 13:00 the hour angle is ~24° west and the declination ~-6.2°: elevation ~44-45°, the sun
    /// to the south-west. Map frames: north_deg turns the bearing, dir is a unit vector.
    #[test]
    fn golan_1973_afternoon_and_map_frame() {
        let s = Sun::new(33.16, 35.79, 1973, 10, 9, 13.0, 2.0, 0.0);
        let p = s.at(0.0);
        assert!((p.el_deg - 44.5).abs() < 1.0, "{p:?}");
        assert!(p.az_deg > 205.0 && p.az_deg < 230.0, "{p:?}");
        assert!((p.dir.x * p.dir.x + p.dir.y * p.dir.y + p.dir.z * p.dir.z - 1.0).abs() < 1e-12);
        assert!(p.dir.x < 0.0 && p.dir.y < 0.0, "south-west on a north-up map: {p:?}");
        let r = Sun { north_deg: 90.0, ..s }.at(0.0);
        assert!((r.map_bearing_deg - (p.az_deg + 90.0).rem_euclid(360.0)).abs() < 1e-9);
        // An hour and a half later the sun is lower and further west.
        let q = s.at(5400.0);
        assert!(q.el_deg < p.el_deg - 10.0 && q.az_deg > p.az_deg);
    }
}
