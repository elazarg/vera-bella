# Pedestrian movement and physiology at `01b2e7c`

**Follow-up at `ddcab03`.** The [walking regression](../../../../crates/sim/tests/foot_weather.rs) reproduced the missing ground factor and passed after the [element movement correction](../../../../crates/sim/src/fidelity.rs). The audit below describes the original snapshot. The change leaves the existing wet and mud coefficients in place.

All 12 era packs use one on-foot physiology model and the same nominal pace table. Six packs supply their own body and fitness distributions. The other six inherit them. All 12 resolve a configured trained profile, so none uses the generic distribution fallback. Inheritance supplies a usable parameter set while leaving local historical evidence missing.

## What the code shares

- The four nominal paces are 0.4 m/s crawl, 1.5 walk, 2.7 quick and 4.2 rush. These are hard-coded nominal inputs. Entity movement adjusts them for slope, terrain, weather ground class, load, fatigue, endurance, body mobility and posture, with additional caps. Terrain can supply explicit going input or use its legacy vegetation-derived factor. The kneeling speed multiplier is 0.6 for non-crawling paces. [Nominal speeds and posture](../../../../crates/sim/src/kernel.rs#L260) · [Entity movement](../../../../crates/sim/src/kernel.rs#L1403) · [Terrain lookup](../../../../crates/core/src/terrain.rs#L947) · [Ground classes](../../../../crates/sim/src/kernel/weather.rs#L44)
- Both tiers call the same metabolic-rate, energy and fatigue functions. Moving cost uses a Pandolf-style loaded walking equation with an authored running extension above 2.2 m/s, fixed metabolic terrain coefficient of 1.2, and uphill-only grade contribution. Actual speed can still respond to terrain. Entity crawling triples the metabolic rate at the same pace but omits the direct load penalty on speed. Resting cost depends on posture and equipment carried. [Metabolic rate](../../../../crates/sim/src/physique.rs#L88) · [Speed factors](../../../../crates/sim/src/physique.rs#L155)
- Critical power is 75% of modeled aerobic maximum. The energy ledger integrates metabolic watts, anaerobic fatigue accumulates above critical power and decays exponentially below it, and a separate endurance ledger uses a Bink-style duration curve capped at critical power. Speed penalties multiply. The load penalty starts above 29% of body mass, and endurance starts reducing speed above half its modeled capacity. The separate rise-work and agility functions also reference body mass, load or fatigue. [Parameters and accounting](../../../../crates/sim/src/physique.rs#L40) · [Rise and agility](../../../../crates/sim/src/physique.rs#L139)
- Sharing physiology leaves differences in how the tiers call it. The element tier uses the same nominal speed and personal factor, and the same slope expression with going on the element track. Its terrain multiplier does not include the entity weather ground multiplier, and its metabolic call uses the element-track uphill grade with crawling set to false. These are code-path differences even when the underlying parameter values are identical. [Element personal pace](../../../../crates/sim/src/fidelity.rs#L434) · [Track movement](../../../../crates/sim/src/fidelity.rs#L531) · [Element accounting](../../../../crates/sim/src/fidelity.rs#L606)

## Effective pack inputs

Mass is in kg. VO₂max is in mL/kg/min. W′ is in metabolic kJ. Means below describe the **trained distribution**, and equipment and approach columns describe configured components of load. Approach additions apply only when the builder selects approach load. Effective carried mass can include further scenario and role components. The JSON records resolved build ranges, units, grades, source text and file paths. [Distribution loading and defaults](../../../../crates/sim/src/physique.rs#L211) · [Builder inputs](../../../../crates/sim/src/scenario.rs#L99) · [Scenario load selector](../../../../crates/data/src/scenario.rs#L1354) · [Machine-readable audit](results.json)

| Pack | Effective physique source | Trained mass / VO₂max / W′ | Equipment / approach addition |
|---|---|---|---|
| classical | classical | 63 / 48 / 70 | 12 / 0 |
| 1415 | classical | 63 / 48 / 70 | 5 / 0 |
| napoleonic | napoleonic | 60 / 48 / 68 | 19 / 0 |
| 1863 | 1863 | 65 / 48 / 72 | 9 / 0 |
| 1879 | 1863 | 65 / 48 / 72 | 9 / 0 |
| 1916 | 1916 | 63 / 48 / 72 | 9 / 0 |
| 1940 | 1944 | 70 / 50 / 80 | 15 / 12 |
| 1943-pacific | 1944 | 70 / 50 / 80 | 15 / 12 |
| 1944 | 1944 | 70 / 50 / 80 | 15 / 12 |
| 1973 | 1973 | 70 / 50 / 80 | 15 / 12 |
| 1982 | 1973 | 70 / 50 / 80 | 15 / 12 |
| 1991 | 1973 | 70 / 50 / 80 | 15 / 12 |

The 1415 pack supplies its own 5 kg equipment entry and inherits all three classical physique profiles. The 1879 pack inherits its physique and equipment from 1863. The 1944 and 1973 profiles are authored in separate files with identical numeric distributions for trained, green and veteran. The two branches inherit their own base values. Napoleonic and 1916 configure trained only: the loader maps missing quality names to the trained profile. Other audited packs have all three profiles. A zero approach addition comes from the loader default where the field is omitted. [1415 equipment](../../../../data/eras/1415/pack.toml#L111) · [1863 profiles](../../../../data/eras/1863/pack.toml#L48) · [1944 profiles](../../../../data/eras/1944/pack.toml#L26) · [1973 profiles](../../../../data/eras/1973/pack.toml#L32) · [Quality and approach defaults](../../../../crates/sim/src/physique.rs#L218)

All configured fitness distributions here are graded D, meaning informed estimates in the code. Trained body mass is C for the 1944 and 1973 branches and D elsewhere. Pack equipment and approach entries are D. Some common coefficients cite controlled studies, and some pack estimates cite proxy cohorts. The grades record the maintainers’ provenance judgment. They do not establish direct measurement of the modeled historical populations or validate the same equations across eras. The repository march and tier-comparison tests check simulated behavior and agreement for their scenarios. This static audit did not run them or estimate historical error. [Grade definitions](../../../../crates/core/src/data.rs#L5) · [Model sources](../../../../crates/sim/src/physique.rs#L40) · [March and tier tests](../../../../crates/sim/tests/physique.rs#L97)

## Reproduce

From the repository root with Python 3.11 or later, extract Git blobs for the pinned revision and compare the result. The script inventories all era manifests, resolves the two audited tables by base and local key precedence, and copies the shared numerical parameters from Rust. It records role-table presence only. Paths and line links above refer to the cited locations at the frozen revision, which can be read with `git show 01b2e7c:path`. [Pack parsing and base resolution](../../../../crates/data/src/lib.rs#L90) · [Table merge precedence](../../../../crates/data/src/inherit.rs#L128)

```sh
output=$(mktemp)
python3 -B docs/research/context/movement/audit.py --out "$output"
cmp "$output" docs/research/context/movement/results.json
```
