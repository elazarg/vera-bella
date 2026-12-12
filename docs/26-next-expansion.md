# A day of ground diversification

Spend the implementation day on three short scenarios: **Greek spear infantry on broken ground, American Civil War cavalry scouting in farm country, and a Mark I tank crew on the Western Front**. Each should earn a place in the gallery for a different reason. The first tests whether a formation stays together, the second whether a commander learns something in time, and the third whether an early armoured vehicle can negotiate the ground at all.

## Implementation check, 12 December 2026

All three encounters have runnable WIP scenarios. The Greek pair is `ridge-open` and
`ridge-outcrop`. The Marsh Creek pair is `vedette-marsh-creek-1863` and
`vedette-marsh-creek-1863-hold`. Flers shipped a different comparison from the one proposed
below: `flers-d1-1916` includes the Mark I and its crew, and `flers-d1-notank-1916` omits them.
The intact-lane versus interrupted-lane comparison is still open.
[Greek results](29-classical.md) · [Marsh Creek results](30-scouting-1863.md) · [Flers results](33-mark-i-1916.md)

For each of the six scenarios, a seed-1, 90-second `rb replay` export matched the independent
`rb gallery --one` export byte for byte. The six files totalled 3,762,394 bytes. Chromium
rendered all six. The local preview is in `out/ground-expansion-preview/` on the shared
checkout. To browse it locally, run the command below from the repository root and open
`http://localhost:8000/`. The scenarios' full-duration results and limitations are recorded in
the three linked reports.

```sh
python3 -m http.server --bind 127.0.0.1 --directory out/ground-expansion-preview 8000
```

## The three builds

| Proposed scenario | Ground assets and battlefield roles | What happens in the replay | Paired check |
|---|---|---|---|
| **Greek ridge, fifth century BCE** · new small era pack | Two small bodies of hoplites with spears and round shields. Follow a front-rank infantryman and the file behind him. | One body comes over a low ridge toward the other. An outcrop divides two neighbouring files. The front can arrive in pieces, pause to recover its shape, or give ground. Individual soldiers remain visible throughout. | Run on open ground, then add the outcrop with the same people, orders and seed. Compare gaps between neighbours and the time the last file regains contact. A changed uniform and a line marching straight through the rock would fail this case. |
| **Pennsylvania farm roads, 1863** · extend the 1863 pack | Carbine-armed mounted scouts, a courier and a headquarters officer. Horses belong to individual riders. | Woodland hides a passing column from the officer. A scout at the wood edge can see it. Sending a rider back delivers the news sooner but leaves one fewer observer when the column’s tail appears. | Branch at the first sighting. Send the courier immediately or hold for a fuller count. Compare what the officer knows at the same clock time and what each report actually contains. |
| **Somme trench belt, 1916** · extend the 1916 pack | A British Mark I Male tank with side-mounted guns, its driver and sponson crew, and accompanying infantry. | The crew takes the tank across torn ground toward a rendezvous. A ditch can leave it behind while infantry continue. The replay shows the rhomboid hull, distinct crew positions, and the point where the two groups lose contact. | Use the same orders on an intact lane and an interrupted lane. Record arrival, separation and final vehicle state. Start with one explicitly authored impassable excavation if the terrain model cannot yet express the vehicle’s crossing envelope. |

These are representative encounters. The Greek equipment is grounded in museum evidence; the outcrop and the two groups are authored. The Pennsylvania case draws on documented cavalry scouting around Gettysburg; its report and delay are invented for the comparison. The Mark I’s shape and side mounts have a surviving museum reference, and ditching is documented on the Somme. One stalled tank establishes that the simulation can represent that outcome. Estimating its historical frequency would take independent evidence. [Metropolitan Museum of Art, hoplite equipment](https://www.metmuseum.org/art/collection/search/250921) · [National Park Service, East Cavalry Field](https://www.nps.gov/gett/learn/historyculture/east-cavalry-field.htm) · [Tank Museum, Mark I](https://tankmuseum.org/tank-nuts/tank-collection/mark-i) · [Tank Museum, tanks at Flers](https://tankmuseum.org/article/tanks-at-flers)

## What fits in 24 hours

Assume one implementer on the shared checkout. Budget five hours at the end for integration and verification. Use short AI-driven encounters and the existing replay viewer.

| Elapsed hours | Work and cutoff |
|---|---|
| 0–2 | Snapshot through the shared queue, select source-backed equipment for each case and capture baseline runs for Maida, Little Round Top and the 1916 raid. Check that a melee-only pack can load, the 1863 pack can spawn horses, and the platform loader can express a side mount. Those three checks expose the main schedule risks early. |
| 2–9 | Build the Greek encounter first. Reuse person movement, existing close-order slots and morale. Give the new pack its own equipment and organisation. Use the two terrain variants to expose loss and recovery of cohesion. Limit the first case to one infantry type per side and short contact. |
| 9–14 | Build the Pennsylvania encounter. Reuse horse fatigue and individual sightings from the Napoleonic mounted model, and the existing message-delivery path. Preserve the observation time in both branches. If report contents need authoring, trigger them on an actual sighting and deliver them through the courier. |
| 14–19 | Build the Mark I as one new 1916 asset and a short rendezvous. Reuse platform crew and terrain movement. Prioritise the distinctive hull, side stations and terrain interaction. If the loader or renderer needs a major platform rewrite, record that blocker and release the first two cases; retain the tank as the first unfinished item. |
| 19–24 | Run each pair from the CLI, repeat the seed, inspect the gallery replays and compare the three baseline scenarios. Use the remaining time to fix what prevents a viewer from seeing each case’s defining outcome. |

**Definition of done.** A scenario ships as a WIP exercise when it loads by name, preserves the identity of its people and equipment, repeats on the same seed, and passes its own paired check. Include a short author’s note with the sourced facts and the authored behavior. List incomplete cases individually. The three checks measure different things: formation integrity, information delay and terrain access. [Era design](06-eras.md) · [Cavalry model](22-cavalry.md) · [Platform model](14-platforms.md) · [Coverage standard](12-coverage.md) · [Development workflow](08-dev-loop.md)

## Where to widen next

| Ground arena | Asset family and roles | New question it would let the simulator answer |
|---|---|---|
| Medieval enclosed field | Archers and dismounted men-at-arms | Can two bodies with different equipment, pace and local views remain distinguishable after they intermingle? |
| Italian river valley, 1944 | Bailey bridge, sapper section and waiting tracked vehicles | Does completing a crossing change the routes that real units can take? A photograph of 214 Field Company provides a starting point for the asset and setting. [National Army Museum collection](https://collection.nam.ac.uk/detail.php?acc=1999-03-88-85) |
| Pacific jungle, WWII | Foot patrol, light machine-gun group, signaller and stretcher bearers | When vegetation separates people by only a short distance, who actually knows where the rest of the patrol is? |
| Basalt highlands, 1973 | Tracked infantry fighting vehicle, vehicle crew and dismount section | Can the same formation operate with a crew aboard and infantry on foot, each seeing and reporting different things? The pack already defines a BMP-1. [1973 catalogue](../data/eras/1973/platforms.toml) |
