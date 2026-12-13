//! General defaults of pack keys (docs/06 §3.11): the one place where a key a pack need not
//! state is given its value, with unit, grade and source like any number of a pack.
//!
//! A reader of a pack table (`read::param` in the catalogue, the doctrine tables, the
//! platforms ...) requires each key it reads: a table that leaves one out fails to load. A key
//! listed here is filled in by the loader, after inheritance ([`crate::inherit`]) and before any
//! reader sees the pack, into every table matching the entry's path that does not state it,
//! as the record `{ value, unit, grade, source }` written below. So:
//! - a pack (or a pack's base) that states the key keeps its own value: nothing changes for it;
//! - a pack that does not state it loads with the default, and `rb check-pack --origins` shows
//!   the key with `default` as the pack that states it (kind = the table's path, entry = the key);
//! - a key not listed here stays required, as before;
//! - a default only fills a table that exists (a pack with no `[defaults.smoke]` has no smoke
//!   grenades, and gets no smoke keys); it never creates one.
//!
//! Every entry is a ledger row (docs/28 §8, rows F*): a general default is a claim about every
//! pack that does not say otherwise, so its source says why it holds in general. Add a default
//! when a key is added to a table every pack must state (the new key then needs no line in the
//! packs that do not use it), or when the same statement is restated in several packs with the
//! same value, unit and grade; then remove the restatements that equal it, proving the refactor
//! with `rb check-pack --dump` before and after (the same lines, sorted: a default is appended to
//! its table) and `rb fingerprint`.
//!
//! Paths: dot-separated keys from the pack's root; `*` matches every key of a table; a key whose
//! value is a `[[list]]` addresses each of its entries (`platform`: every platform). A path starting with `doctrine.` applies to each doctrine as resolved
//! through its `parent` chain (`doctrine.*.tank`: the tank table of every doctrine that has one).
use crate::inherit::Origin;
use crate::{Table, Value};

/// One general default: the key `key` of every table at `path`.
#[derive(Clone, Copy, Debug)]
pub struct KeyDefault {
    /// The table: `defaults.smoke`, `doctrine.*.tank`, `platform` (each entry of the list).
    pub path: &'static str,
    pub key: &'static str,
    /// The number as it would be written in a pack (`1.5`, `0.0`): it is stored as written.
    pub value: &'static str,
    pub unit: &'static str,
    /// A, B, C, D or T (docs/06 §3.1).
    pub grade: &'static str,
    pub source: &'static str,
    /// The scenarios the number was fitted on (`fit_on`, docs/06 §3.13); empty: not fitted.
    pub fit_on: &'static [&'static str],
    /// `value` is a TOML value written as is (an inline table of codes, such as the words of
    /// command), not a number: no unit, grade or source is added.
    pub raw: bool,
}

/// The fields every default shares unless it says otherwise (`..R`).
pub const R: KeyDefault = KeyDefault { path: "", key: "", value: "", unit: "", grade: "D", source: "", fit_on: &[], raw: false };

const THROW: &str = "time to take, arm and throw a hand grenade, estimate (general default: one figure for any hand-thrown grenade of 0.4-0.8 kg; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.11)";
const LAND: &str = "impact of a 0.5-0.8 kg grenade or canister on hard ground, estimate (general default: a dull thud or clatter, well above quiet-country ambient within a few metres; soft ground and grass damp it, rb-senses LAND_SOFT_DB; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.11)";
const PRONE: &str = "longest throw lying down, estimate (general default: about half the standing throw, the arm only; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.13)";
const NO_BURST: &str = "no burst: a smoke grenade has no bursting charge (general default, docs/06 §3.11)";

/// The general defaults, by table. Order is the order a default is appended to its table.
pub const KEYS: &[KeyDefault] = &[
    // Hand grenades (rb-data catalogue: [defaults.frag] completes every frag throwable).
    KeyDefault { path: "defaults.frag", key: "throw_s", value: "1.5", unit: "s", grade: "D", source: THROW, ..R },
    KeyDefault { path: "defaults.frag", key: "land_db", value: "70.0", unit: "dB SPL @1m", grade: "D", source: LAND, ..R },
    // D3 (docs/06 §3.13): stated alike in 1916, 1944 and 1973 before.
    KeyDefault { path: "defaults.frag", key: "max_range_prone_m", value: "18.0", unit: "m", grade: "D", source: PRONE, ..R },
    KeyDefault { path: "defaults.frag", key: "burst_db", value: "165.0", unit: "dB SPL @1m", grade: "D", source: "burst level of a hand grenade's ~50-250 g filling, estimate (general default: one figure for any fragmentation hand grenade; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.13)", ..R },
    // Smoke grenades ([defaults.smoke]).
    KeyDefault { path: "defaults.smoke", key: "throw_s", value: "1.5", unit: "s", grade: "D", source: THROW, ..R },
    KeyDefault { path: "defaults.smoke", key: "fuse_s", value: "0.0", unit: "s", grade: "D", source: "the smoke source starts where the grenade lands, at release (no fuse delay modelled; general default, docs/06 §3.11)", ..R },
    KeyDefault { path: "defaults.smoke", key: "burst_db", value: "0.0", unit: "dB SPL @1m", grade: "D", source: NO_BURST, ..R },
    KeyDefault { path: "defaults.smoke", key: "danger_radius_m", value: "0.0", unit: "m", grade: "D", source: NO_BURST, ..R },
    KeyDefault { path: "defaults.smoke", key: "land_db", value: "70.0", unit: "dB SPL @1m", grade: "D", source: LAND, ..R },
    // D3 (docs/06 §3.13): the throws of a 0.5-0.7 kg canister; 1916 stated 25 m standing, 1944 and
    // 1973 30 m; the prone throw stated alike in the three.
    KeyDefault { path: "defaults.smoke", key: "max_range_standing_m", value: "30.0", unit: "m", grade: "C", source: "FM 23-30 (1988), the AN-M8 HC smoke grenade (0.7 kg): 'an average soldier can throw it 30 meters' (also FAS, m8-hc); taken for any 0.5-0.7 kg smoke canister thrown standing or kneeling (the 1916 No. 27 and Rauchhandgranate, 0.6 kg; general default, docs/06 §3.13: 1916 stated 25 m, 1944 and 1973 30 m, all estimates)", ..R },
    KeyDefault { path: "defaults.smoke", key: "max_range_prone_m", value: "15.0", unit: "m", grade: "D", source: PRONE, ..R },
    // D5 (docs/06 §3.15): the horse's physiology is the species' (rb-core mount::HorseType); its
    // size, gaits, VO2max and W' are the breed's and stay in each pack. Stated alike, with the
    // same grade, by every horse of the napoleonic, 1863 and 1917-palestine packs before.
    KeyDefault { path: "horse.*", key: "canter_m_s", value: "5.0", unit: "m/s", grade: "D", source: "the canter between the trot (8 mph, Nolan 1853) and the gallop of a troop horse, estimate (general default: any horse; the napoleonic heavy and light horse, the 1863 and 1917 troop horses stated it alike)", ..R },
    KeyDefault { path: "horse.*", key: "cp_fraction", value: "0.7", unit: "1", grade: "D", source: "critical power ~70 % of VO2max as in man (docs/19); horses' lactate threshold (VLa4) near 9.5 m/s in fit warmbloods (Léguillette 2020) lies above, estimate (general default: any horse, docs/22 §2)", ..R },
    KeyDefault { path: "horse.*", key: "recovery_k", value: "15.0", unit: "1", grade: "T", source: "a horse blown by a charge needs minutes to recover its wind (heart rate back toward rest in 5-10 min after a gallop); the man's Skiba recovery (tau = W'/(CP-P)) gives seconds at a horse's power, so it is slowed this many times; tuned to ~3 min on the napoleonic cavalry drills (general default: any horse, docs/22 §2)", fit_on: &["drill-cavalry-line", "drill-cavalry-square"], ..R },
    KeyDefault { path: "horse.*", key: "cost_a", value: "0.65", unit: "W/kg", grade: "B", source: "standing metabolic rate 1.94 ml O2/kg/min (Minetti 1999, J Exp Biol 202: 2329-2338; general default: any horse)", ..R },
    KeyDefault { path: "horse.*", key: "cost_b", value: "2.0", unit: "J/kg/m", grade: "C", source: "cost of transport ~1.5-2.2 J/kg/m at the walk, trot and gallop (Minetti 1999), with load (general default: any horse)", ..R },
    KeyDefault { path: "horse.*", key: "cost_c", value: "0.12", unit: "J s/kg/m2", grade: "D", source: "the cost rising toward ~4 J/kg/m at racing speed (Hoyt & Taylor 1981, Nature 292: 239-240), estimate (general default: any horse)", ..R },
    KeyDefault { path: "horse.*", key: "blown_at", value: "0.85", unit: "1", grade: "D", source: "estimate: blown (no more than a trot) when most of W' is spent (general default: any horse)", ..R },
    KeyDefault { path: "horse.*", key: "recover_at", value: "0.35", unit: "1", grade: "D", source: "estimate: its wind back when two thirds of W' has come back (general default: any horse)", ..R },
    // D5: the cavalry drill's keys no source distinguishes between armies (rb-doctrine
    // cavalry::Drill): the napoleonic French drill's estimates, which the 1863 Union and the 1917
    // Light Horse tables restated "as the napoleonic cavalry". A squadron's frontage, depth and the
    // ranges of its trot, gallop and charge are the army's and stay in each pack.
    KeyDefault { path: "doctrine.*.cavalry", key: "officer_ahead_m", value: "3.0", unit: "m", grade: "D", source: "the squadron leader a horse's length ahead of the centre, estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "rally_m", value: "150.0", unit: "m", grade: "D", source: "the squadron rallies behind, out of musket range of a square's face, estimate (Siborne p. 160: the lancers drew off to re-form; general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "rally_s", value: "120.0", unit: "s", grade: "D", source: "to rally and dress the ranks, estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "recharge_fatigue", value: "0.3", unit: "1", grade: "D", source: "the officer waits for his horses' wind (W' used) before he charges again, estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "pursue_m", value: "60.0", unit: "m", grade: "D", source: "a trooper rides at a fleeing man this close, estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "melee_s", value: "60.0", unit: "s", grade: "D", source: "the mêlée or pursuit before the trumpet sounds the rally, estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "pistol_m", value: "8.0", unit: "m", grade: "D", source: "a pistol or carbine fired from the saddle at a few paces (troopers riding round a square), estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "guide_cone_rad", value: "0.52", unit: "rad", grade: "D", source: "the squadron leader directs the charge on the body in front of him, within ~30 degrees either side of his front, estimate (docs/22 §4: the guide; general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "guide_gap_m", value: "10.0", unit: "m", grade: "D", source: "men closer than this across the front are one body to ride at (a line's company intervals are a few paces; separate rallying squares stand farther apart), estimate (general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "incline_rad", value: "0.46", unit: "rad", grade: "D", source: "the incline at the walk and trot: each horse half a length aside for every length forward (~26 degrees), the line kept parallel; estimate after the 1799 Regulations' incline (the angle not read; general default: any cavalry drill)", ..R },
    KeyDefault { path: "doctrine.*.cavalry", key: "charge_incline_rad", value: "0.25", unit: "rad", grade: "D", source: "at the gallop and the charge the files keep knee to knee only on a slight oblique (~14 degrees), estimate; Siborne pp. 159-160: the lancers came across the 42nd's front onto it (general default: any cavalry drill)", ..R },
    // the codes of the words of command (rb-doctrine cavalry, close_order `Words`): identifiers,
    // not quantities, one set for every army
    KeyDefault { path: "doctrine.*.cavalry", key: "words", value: "{ walk = 21, trot = 22, gallop = 23, charge = 24, halt = 25, rally = 26 }", raw: true, ..R },
    // D5: the close-order drill's keys stated alike wherever the table exists (rb-doctrine
    // close_order::CloseOrder); every other key of the table is the army's.
    KeyDefault { path: "doctrine.*.close_order", key: "words", value: "{ make_ready = 1, present = 2, fire = 3, charge = 4, halt = 5, forward = 6, fire_at_will = 7, cover = 8, form = 9 }", raw: true, ..R },
    KeyDefault { path: "doctrine.*.close_order", key: "word_s", value: "0.8", unit: "s", grade: "D", source: "one beat of ordinary time between words of command, estimate for any army (Dundas 1798 gives it for the British firings, 1/75 min: B in the napoleonic British table; the French, 1863 Union and hoplite tables stated it alike as D; general default)", ..R },
    KeyDefault { path: "doctrine.*.close_order", key: "reform_quiet_s", value: "60.0", unit: "s", grade: "D", source: "the officer forms his men again after a minute with no round near him; estimate (general default: any formed body; the napoleonic, 1863 and classical tables stated it alike)", ..R },
    KeyDefault { path: "doctrine.*.close_order", key: "charge_pace_m", value: "0.0", unit: "m", grade: "D", source: "no charge step: the body advances at its pace to contact, or receives the attack at the halt (0: the rule is off; general default, docs/06 §3.15)", ..R },
];

/// The record a default is filled in as.
pub fn record(d: &KeyDefault) -> Value {
    if d.raw { return crate::toml::parse(&format!("v = {}", d.value)).ok().and_then(|t| t.get("v").cloned()).unwrap_or(Value::Str(d.value.into())) }
    let mut t = Table::default();
    t.entries.push(("value".into(), Value::Num(d.value.into())));
    t.entries.push(("unit".into(), Value::Str(d.unit.into())));
    t.entries.push(("grade".into(), Value::Str(d.grade.into())));
    t.entries.push(("source".into(), Value::Str(d.source.into())));
    if !d.fit_on.is_empty() { t.entries.push(("fit_on".into(), Value::Array(d.fit_on.iter().map(|s| Value::Str((*s).into())).collect()))); }
    Value::Table(t)
}

/// Fill `defaults` into every matching table of `root` (paths not under `doctrine.`) and of the
/// resolved `doctrines`; one [`Origin`] (from `default`) per key filled.
pub fn apply(defaults: &[KeyDefault], root: &mut Table, doctrines: &mut [(String, Table)], origins: &mut Vec<Origin>) {
    for d in defaults {
        let segs: Vec<&str> = d.path.split('.').collect();
        match segs.split_first() {
            Some((&"doctrine", rest)) => {
                let Some((id, rest)) = rest.split_first() else { continue };
                for (name, t) in doctrines.iter_mut() {
                    if *id != "*" && *id != name.as_str() { continue }
                    fill(t, rest, &format!("doctrine.{name}"), d, origins);
                }
            }
            _ => fill(root, &segs, "", d, origins),
        }
    }
}

/// Fill default `d` into the tables at `segs` below `t` (whose path is `at`).
fn fill(t: &mut Table, segs: &[&str], at: &str, d: &KeyDefault, origins: &mut Vec<Origin>) {
    let join = |k: &str| if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
    let Some((first, rest)) = segs.split_first() else {
        if t.get(d.key).is_none() {
            t.entries.push((d.key.to_string(), record(d)));
            origins.push(Origin { kind: at.to_string(), entry: d.key.to_string(), from: "default".into(), replaces: false, numbers: 1 });
        }
        return
    };
    for (k, v) in t.entries.iter_mut() {
        if *first != "*" && *first != k.as_str() { continue }
        let here = join(k);
        match v {
            Value::Table(s) => fill(s, rest, &here, d, origins),
            Value::Array(a) => for (i, x) in a.iter_mut().enumerate() {
                if let Value::Table(s) = x {
                    let name = s.get("name").and_then(Value::as_str).map_or_else(|| i.to_string(), str::to_string);
                    fill(s, rest, &format!("{here}[{name}]"), d, origins)
                }
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pack;

    const SMOKE: KeyDefault = KeyDefault { path: "defaults.smoke", key: "burst_db", value: "0.0", unit: "dB", grade: "D", source: "no burst", ..R };
    const TANK: KeyDefault = KeyDefault { path: "doctrine.*.tank", key: "shift_m", value: "30", unit: "m", grade: "D", source: "general", ..R };
    const PLAT: KeyDefault = KeyDefault { path: "platform", key: "crew", value: "4", unit: "men", grade: "C", source: "general", ..R };

    fn parse(src: &str) -> Table { crate::toml::parse(src).unwrap() }

    #[test]
    fn fills_only_what_is_missing_and_only_existing_tables() {
        let mut root = parse("[defaults.smoke]\nland_db = 70.0\n[defaults.frag]\nthrow_s = 1.5\n[[platform]]\nname = \"a\"\ncrew = 3\n[[platform]]\nname = \"b\"\n");
        let mut doctrines = vec![("us".to_string(), parse("[tank]\nshift_m = 40\n")), ("de".to_string(), parse("[tank]\nx = 1\n")), ("old".to_string(), parse("a = 1\n"))];
        let mut o = vec![];
        apply(&[SMOKE, TANK, PLAT], &mut root, &mut doctrines, &mut o);
        let smoke = root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("smoke")).and_then(Value::as_table).unwrap();
        assert_eq!(smoke.get("burst_db"), Some(&record(&SMOKE)));
        assert!(root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("frag")).and_then(Value::as_table).unwrap().get("burst_db").is_none(), "another table");
        let plats = root.get("platform").and_then(Value::as_array).unwrap();
        assert_eq!(plats[0].as_table().unwrap().get("crew"), Some(&Value::Num("3".into())), "a stated key is kept");
        assert_eq!(plats[1].as_table().unwrap().get("crew"), Some(&record(&PLAT)));
        assert_eq!(doctrines[0].1.get("tank").and_then(Value::as_table).unwrap().get("shift_m"), Some(&Value::Num("40".into())));
        assert_eq!(doctrines[1].1.get("tank").and_then(Value::as_table).unwrap().get("shift_m"), Some(&record(&TANK)));
        assert!(doctrines[2].1.get("tank").is_none(), "a table is never created");
        let got: Vec<(String, String, String)> = o.iter().map(|x| (x.kind.clone(), x.entry.clone(), x.from.clone())).collect();
        assert_eq!(got, [("defaults.smoke".into(), "burst_db".into(), "default".into()), ("doctrine.de.tank".into(), "shift_m".into(), "default".into()), ("platform[b]".into(), "crew".into(), "default".into())]);
    }

    /// The built-in defaults through the loader: a pack without the keys loads with them, a pack
    /// stating one keeps its own, and the defaults are well-formed records.
    #[test]
    fn loader_applies_the_general_defaults() {
        for d in KEYS {
            if d.raw { assert!(!matches!(record(d), Value::Str(_)), "{}.{}: raw value does not parse", d.path, d.key); continue }
            assert!(crate::read::grade(d.grade, d.key).is_ok() && d.value.parse::<f64>().is_ok() && !d.source.is_empty() && !d.unit.is_empty(), "{}.{}", d.path, d.key);
        }
        let files = [("pack.toml", "id = \"x\"\ntitle = \"t\"\n[defaults.smoke]\nmass_kg = { unit = \"kg\", grade = \"D\", source = \"s\" }\nland_db = { value = 60.0, unit = \"dB SPL @1m\", grade = \"C\", source = \"mine\" }\n")];
        let p = Pack::from_files(&files).unwrap();
        let smoke = p.root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("smoke")).and_then(Value::as_table).unwrap();
        assert_eq!(smoke.get("land_db").and_then(Value::as_table).and_then(|r| r.get("value")), Some(&Value::Num("60.0".into())));
        assert_eq!(smoke.get("burst_db").and_then(Value::as_table).and_then(|r| r.get("source")).and_then(Value::as_str), Some(NO_BURST));
        assert!(p.origins.iter().any(|o| o.kind == "defaults.smoke" && o.entry == "burst_db" && o.from == "default"));
        assert!(!p.origins.iter().any(|o| o.entry == "land_db" && o.from == "default"));
        assert!(p.root.get("defaults").and_then(Value::as_table).unwrap().get("frag").is_none());
    }
}
