//! The built-in era packs' files, embedded in the `rb` binary (`include_str!`) and installed
//! into rb-data before any command runs (`rb_data::embed`). Only the binary's crate includes
//! this file, so editing a pack's TOML recompiles this small crate and relinks, never the
//! harness library or the crates below it (docs/09 WP 0.5). Tests read the same files from the
//! source tree; `tests::embedded_tables_match_the_tree` keeps the two lists in step.
use rb_data::PackFiles;

const P1944: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/1944/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/1944/weapons.toml")),
    ("doctrine/us.toml", include_str!("../../../data/eras/1944/doctrine/us.toml")),
    ("doctrine/german.toml", include_str!("../../../data/eras/1944/doctrine/german.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/1944/org/roles.toml")),
    ("org/us.toml", include_str!("../../../data/eras/1944/org/us.toml")),
    ("org/german.toml", include_str!("../../../data/eras/1944/org/german.toml")),
    ("validation.toml", include_str!("../../../data/eras/1944/validation.toml")),
    ("platforms.toml", include_str!("../../../data/eras/1944/platforms.toml")),
    ("engineering.toml", include_str!("../../../data/eras/1944/engineering.toml")),
    ("scenarios/drill-wire-cutters.toml", include_str!("../../../data/eras/1944/scenarios/drill-wire-cutters.toml")),
    ("scenarios/drill-wire-bangalore.toml", include_str!("../../../data/eras/1944/scenarios/drill-wire-bangalore.toml")),
    ("scenarios/drill-mine-lane.toml", include_str!("../../../data/eras/1944/scenarios/drill-mine-lane.toml")),
    ("scenarios/drill-mine-blunder.toml", include_str!("../../../data/eras/1944/scenarios/drill-mine-blunder.toml")),
    ("scenarios/drill-tank-mines.toml", include_str!("../../../data/eras/1944/scenarios/drill-tank-mines.toml")),
    ("scenarios/omaha-dog-white.toml", include_str!("../../../data/eras/1944/scenarios/omaha-dog-white.toml")),
    ("scenarios/hedgerow.toml", include_str!("../../../data/eras/1944/scenarios/hedgerow.toml")),
    ("scenarios/drill-squad-us.toml", include_str!("../../../data/eras/1944/scenarios/drill-squad-us.toml")),
    ("scenarios/bocage.toml", include_str!("../../../data/eras/1944/scenarios/bocage.toml")),
    ("scenarios/lanzerath.toml", include_str!("../../../data/eras/1944/scenarios/lanzerath.toml")),
    ("scenarios/brecourt.toml", include_str!("../../../data/eras/1944/scenarios/brecourt.toml")),
    ("scenarios/cqb-pair-supported.toml", include_str!("../../../data/eras/1944/scenarios/cqb-pair-supported.toml")),
    ("scenarios/drill-tank-range.toml", include_str!("../../../data/eras/1944/scenarios/drill-tank-range.toml")),
    ("scenarios/singling-lite.toml", include_str!("../../../data/eras/1944/scenarios/singling-lite.toml")),
    ("scenarios/drill-tank-gunnery.toml", include_str!("../../../data/eras/1944/scenarios/drill-tank-gunnery.toml")),
    ("scenarios/drill-tank-he.toml", include_str!("../../../data/eras/1944/scenarios/drill-tank-he.toml")),
    ("scenarios/singling.toml", include_str!("../../../data/eras/1944/scenarios/singling.toml")),
    ("scenarios/kommerscheidt.toml", include_str!("../../../data/eras/1944/scenarios/kommerscheidt.toml")),
    ("scenarios/kommerscheidt-real.toml", include_str!("../../../data/eras/1944/scenarios/kommerscheidt-real.toml")),
    ("terrain/kommerscheidt.toml", include_str!("../../../data/eras/1944/terrain/kommerscheidt.toml")),
    ("scenarios/lanzerath-real.toml", include_str!("../../../data/eras/1944/scenarios/lanzerath-real.toml")),
    ("terrain/lanzerath.toml", include_str!("../../../data/eras/1944/terrain/lanzerath.toml")),
    ("scenarios/hedgerow-company.toml", include_str!("../../../data/eras/1944/scenarios/hedgerow-company.toml")),
    ("scenarios/drill-atgun-column.toml", include_str!("../../../data/eras/1944/scenarios/drill-atgun-column.toml")),
    ("scenarios/drill-atgun-assault.toml", include_str!("../../../data/eras/1944/scenarios/drill-atgun-assault.toml")),
    ("scenarios/drill-atgun-displace.toml", include_str!("../../../data/eras/1944/scenarios/drill-atgun-displace.toml")),
    ("scenarios/la-fiere.toml", include_str!("../../../data/eras/1944/scenarios/la-fiere.toml")),
    ("scenarios/drill-mg-sustained.toml", include_str!("../../../data/eras/1944/scenarios/drill-mg-sustained.toml")),
    ("scenarios/drill-dawn-patrol.toml", include_str!("../../../data/eras/1944/scenarios/drill-dawn-patrol.toml")),
    ("scenarios/drill-tank-dust.toml", include_str!("../../../data/eras/1944/scenarios/drill-tank-dust.toml")),
];
const P1916: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/1916/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/1916/weapons.toml")),
    ("doctrine/british.toml", include_str!("../../../data/eras/1916/doctrine/british.toml")),
    ("doctrine/german.toml", include_str!("../../../data/eras/1916/doctrine/german.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/1916/org/roles.toml")),
    ("org/british.toml", include_str!("../../../data/eras/1916/org/british.toml")),
    ("org/german.toml", include_str!("../../../data/eras/1916/org/german.toml")),
    ("validation.toml", include_str!("../../../data/eras/1916/validation.toml")),
    ("engineering.toml", include_str!("../../../data/eras/1916/engineering.toml")),
    ("scenarios/raid-1916.toml", include_str!("../../../data/eras/1916/scenarios/raid-1916.toml")),
    ("scenarios/drill-wire-shelling-1916.toml", include_str!("../../../data/eras/1916/scenarios/drill-wire-shelling-1916.toml")),
    ("platforms.toml", include_str!("../../../data/eras/1916/platforms.toml")),
    ("scenarios/flers-d1-1916.toml", include_str!("../../../data/eras/1916/scenarios/flers-d1-1916.toml")),
    ("scenarios/flers-d1-notank-1916.toml", include_str!("../../../data/eras/1916/scenarios/flers-d1-notank-1916.toml")),
];

const NAPOLEONIC: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/napoleonic/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/napoleonic/weapons.toml")),
    ("doctrine/british.toml", include_str!("../../../data/eras/napoleonic/doctrine/british.toml")),
    ("doctrine/french.toml", include_str!("../../../data/eras/napoleonic/doctrine/french.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/napoleonic/org/roles.toml")),
    ("org/british.toml", include_str!("../../../data/eras/napoleonic/org/british.toml")),
    ("org/french.toml", include_str!("../../../data/eras/napoleonic/org/french.toml")),
    ("validation.toml", include_str!("../../../data/eras/napoleonic/validation.toml")),
    ("scenarios/maida-1806.toml", include_str!("../../../data/eras/napoleonic/scenarios/maida-1806.toml")),
    ("scenarios/hougoumont-1815.toml", include_str!("../../../data/eras/napoleonic/scenarios/hougoumont-1815.toml")),
    ("scenarios/hougoumont-1815-wall.toml", include_str!("../../../data/eras/napoleonic/scenarios/hougoumont-1815-wall.toml")),
    ("scenarios/drill-musketry-rain.toml", include_str!("../../../data/eras/napoleonic/scenarios/drill-musketry-rain.toml")),
    ("cavalry.toml", include_str!("../../../data/eras/napoleonic/cavalry.toml")),
    ("org/quatre_bras.toml", include_str!("../../../data/eras/napoleonic/org/quatre_bras.toml")),
    ("scenarios/quatre-bras-1815.toml", include_str!("../../../data/eras/napoleonic/scenarios/quatre-bras-1815.toml")),
    ("scenarios/quatre-bras-1815-69th.toml", include_str!("../../../data/eras/napoleonic/scenarios/quatre-bras-1815-69th.toml")),
    ("scenarios/drill-cavalry-square.toml", include_str!("../../../data/eras/napoleonic/scenarios/drill-cavalry-square.toml")),
    ("scenarios/drill-cavalry-line.toml", include_str!("../../../data/eras/napoleonic/scenarios/drill-cavalry-line.toml")),
    ("scenarios/drill-square-forming.toml", include_str!("../../../data/eras/napoleonic/scenarios/drill-square-forming.toml")),
];

const P1973: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/1973/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/1973/weapons.toml")),
    ("platforms.toml", include_str!("../../../data/eras/1973/platforms.toml")),
    ("doctrine/israel.toml", include_str!("../../../data/eras/1973/doctrine/israel.toml")),
    ("doctrine/syria.toml", include_str!("../../../data/eras/1973/doctrine/syria.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/1973/org/roles.toml")),
    ("org/israel.toml", include_str!("../../../data/eras/1973/org/israel.toml")),
    ("org/syria.toml", include_str!("../../../data/eras/1973/org/syria.toml")),
    ("validation.toml", include_str!("../../../data/eras/1973/validation.toml")),
    ("scenarios/valley-of-tears.toml", include_str!("../../../data/eras/1973/scenarios/valley-of-tears.toml")),
    ("terrain/valley-of-tears.toml", include_str!("../../../data/eras/1973/terrain/valley-of-tears.toml")),
];

const P1863: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/1863/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/1863/weapons.toml")),
    ("doctrine/union.toml", include_str!("../../../data/eras/1863/doctrine/union.toml")),
    ("doctrine/confederate.toml", include_str!("../../../data/eras/1863/doctrine/confederate.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/1863/org/roles.toml")),
    ("org/union.toml", include_str!("../../../data/eras/1863/org/union.toml")),
    ("org/confederate.toml", include_str!("../../../data/eras/1863/org/confederate.toml")),
    ("validation.toml", include_str!("../../../data/eras/1863/validation.toml")),
    ("scenarios/little-round-top-1863.toml", include_str!("../../../data/eras/1863/scenarios/little-round-top-1863.toml")),
    ("scenarios/little-round-top-1863-real.toml", include_str!("../../../data/eras/1863/scenarios/little-round-top-1863-real.toml")),
    ("terrain/little-round-top.toml", include_str!("../../../data/eras/1863/terrain/little-round-top.toml")),
    ("cavalry.toml", include_str!("../../../data/eras/1863/cavalry.toml")),
    ("terrain/marsh-creek.toml", include_str!("../../../data/eras/1863/terrain/marsh-creek.toml")),
    ("scenarios/drill-vedette.toml", include_str!("../../../data/eras/1863/scenarios/drill-vedette.toml")),
    ("scenarios/vedette-marsh-creek-1863.toml", include_str!("../../../data/eras/1863/scenarios/vedette-marsh-creek-1863.toml")),
    ("scenarios/vedette-marsh-creek-1863-hold.toml", include_str!("../../../data/eras/1863/scenarios/vedette-marsh-creek-1863-hold.toml")),
];

const CLASSICAL: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/classical/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/classical/weapons.toml")),
    ("doctrine/hoplite.toml", include_str!("../../../data/eras/classical/doctrine/hoplite.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/classical/org/roles.toml")),
    ("org/hoplites.toml", include_str!("../../../data/eras/classical/org/hoplites.toml")),
    ("validation.toml", include_str!("../../../data/eras/classical/validation.toml")),
    ("scenarios/ridge-open.toml", include_str!("../../../data/eras/classical/scenarios/ridge-open.toml")),
    ("scenarios/ridge-outcrop.toml", include_str!("../../../data/eras/classical/scenarios/ridge-outcrop.toml")),
];

const P1943_PACIFIC: PackFiles = &[
    ("pack.toml", include_str!("../../../data/eras/1943-pacific/pack.toml")),
    ("weapons.toml", include_str!("../../../data/eras/1943-pacific/weapons.toml")),
    ("doctrine/us.toml", include_str!("../../../data/eras/1943-pacific/doctrine/us.toml")),
    ("doctrine/japanese.toml", include_str!("../../../data/eras/1943-pacific/doctrine/japanese.toml")),
    ("org/roles.toml", include_str!("../../../data/eras/1943-pacific/org/roles.toml")),
    ("org/us.toml", include_str!("../../../data/eras/1943-pacific/org/us.toml")),
    ("org/japanese.toml", include_str!("../../../data/eras/1943-pacific/org/japanese.toml")),
    ("validation.toml", include_str!("../../../data/eras/1943-pacific/validation.toml")),
    ("scenarios/jungle-patrol-day.toml", include_str!("../../../data/eras/1943-pacific/scenarios/jungle-patrol-day.toml")),
    ("scenarios/jungle-patrol-dusk.toml", include_str!("../../../data/eras/1943-pacific/scenarios/jungle-patrol-dusk.toml")),
    ("scenarios/jungle-patrol-night.toml", include_str!("../../../data/eras/1943-pacific/scenarios/jungle-patrol-night.toml")),
];

/// Every built-in pack (rb-data `BUILTIN`), by id.
pub const BUILTIN: &[(&str, PackFiles)] = &[("1944", P1944), ("1916", P1916), ("napoleonic", NAPOLEONIC), ("1973", P1973), ("1863", P1863), ("classical", CLASSICAL), ("1943-pacific", P1943_PACIFIC)];
