# Three follow-ups to the catalogue review

15 December 2026 · Engine and packs `b9709f23f621` · [Measurements](recheck.json) · [Original review](README.md) · [Crew 90](../battalion/movement.md)

**The opening burst came from people with no assigned stock.** A separate map problem let people take part beyond the visible boundary. A third problem concerned interpretation. The deadline itself can assign a result that sounds conclusive. The new viewer shows when this happens.

These are selected follow-ups to the archived [310 windows](windows.csv). The same 120 rosters build across 19 packs. The comparisons below use two seeds apiece, except for the single paired medical shift. No winner or historical rate was used as a target.

## Which opening reports should survive?

The old shared rule treated any zero as an empty balance. The [new check](../../../crates/doctrine/src/regiment.rs) asks first whether the person has a stock account. A zero with zero capacity creates no report. An assigned account can still open low or empty. The small test follows an unassigned person through allocation, a falling count and exhaustion. It checks the two initially short accounts separately.

| Opening on either seed | Reports at 0 s before → after | Further reports through 30 s before → after |
|---|---:|---:|
| Rorke’s Drift | 1,078 → 98 | 20 → 0 |
| Open-ground drill | 588 → 0 | 12 → 0 |

The remaining 98 opening reports all came from the low-stock branch. The [old traces](followup.json) put the later burst at 2.5 s. It disappeared without changing the supervisor rule. The check preserves an initial warning even when the sender only knows the opening balance. It leaves open how well that warning describes need and how the messages affect later decisions.

For Little Round Top, the entire 30-second chronology on each seed matched its counterpart on `b3d723267cf0`. The [script](recheck.py) hashes the parsed, sorted JSON after dropping only the build ID and the new terminal record. The two stored hashes also cover the options, pack hash and person identifiers.

## When is the whole group on the map?

These two layouts require space for everyone when a group enters. The engine can still hold a group outside until its scheduled time.

* **Route drill.** The old file placed six of twelve people south of the field. Adding 64 m of depth and translating the start, wood, named points and destination together preserved the route distances. All twelve start inside on 16 test seeds. All whole-second samples through completion at 228 s and 223 s were inside on seeds 1 and 2. The [existing corner-cutting issue](../../../data/eras/1944/scenarios/drill-kit-via.toml) remains separate.
* **Bénouville.** The 24-person group still enters at 900 s. Its reference point moved 20 m west within the same crop. This is an assumed entry convention. Seven people had appeared outside at 901 s on seed 1. Across both new replays, all 139 people were inside or on the edge at every whole second from 901 through 930. The original two persistent outliers still received message 301 at 907.5 s on seed 1.

The roster check uses the intended positions at entry. The replay check uses coordinates rounded to 0.1 m. A sample on the boundary cannot resolve smaller excursions, and the samples say nothing about motion between them. No pack emitted a roster warning.

## What actually stopped the run?

| Case | At 30 s on both seeds | Longer window, seed 1 | Longer window, seed 2 |
|---|---|---|---|
| Arrival drill | Held at deadline, 12 present | Held at deadline, 600 s | Held at deadline, 600 s |
| Pair | Held at deadline | Rule met at 40 s, defence broke | Rule met at 38 s, defence broke |
| Team | Held at deadline | Rule met at 47 s, defence broke | Rule met at 46 s, defence broke |

All six short and long pairs agreed on identity and the recorded first observations strictly before 30 s. In the arrival drill ten more people entered at 90 s in both long runs. The short label gives no evidence about them. In the other two exercises, extending the window to 180 s gave a different answer on both seeds.

The [terminal record](../../../render/SCHEMA.md) separates three questions. Did the clock reach the limit? Did the selected rule require that limit? Did it cut short a planned follow-up? An event at the deadline can satisfy an independent rule. Tests cover that tie and both partial and complete follow-up. During playback the viewer withholds the explanation until the end. Older recordings without the record keep their old display. The 120-case archive remains at its original revision, so its `at_limit` column alone cannot answer all three questions.

## What survived a change of clock?

[The borrowed ambulance](../battalion/movement.md) carried the same eight cases for A. The two clocks agreed on who took responsibility and when the desk heard about it. They disagreed on the return to C by **220 seconds**. The total number of completions hid changes to 24 case histories and six reports.

That closes the three comparisons. The subsequent [field exercise](../field/README.md) extends this check to the whole medical battalion and reaches the organization and field support milestone. One physically simulated vehicle carrying a manifest in a service exercise provides limited evidence about several services working together in an independent setting.

## Reproduce

From the repository root, build the engine and run the checks in sequence. The script generates fresh replays in a temporary directory and checks the roster sizes against the archived inventory. The output omits the build ID so an unchanged result can be compared across builds.

```sh
cargo build --release --locked -p rb-harness --bin rb
src=docs/research/review
dir=$(mktemp -d)
python3 -B "$src/recheck.py" --rb target/release/rb > "$dir/recheck.json"
cmp "$dir/recheck.json" "$src/recheck.json"
```

For the separate medical ledger and offline map, follow the [paired shift instructions](../battalion/movement.md#reproduce).
