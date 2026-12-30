# The battle catalogue

[Browse all first passes](http://127.0.0.1:8765/?library=first) ·
[Battle atlas](http://127.0.0.1:8765/?library=history) ·
[All scenarios](http://127.0.0.1:8765/?library=all)

These links use the local server started by [`tools/watch`](../README.md#start-a-live-simulation).
The 148 additions below are **first passes**. Each simulates a local action
within a battle. The date on the pin is the day of that action. The troops,
orders, ground and initial reports are starting assumptions. A campaign
label collects independent runs. No event in one action changes another.

For example, [Gettysburg](http://127.0.0.1:8765/?scene=gettysburg-angle&seed=1)
opens above two reduced Confederate wings. Follow one, then use **J** to see
the line at the wall. Change the seed and see how long the two wings stay
together. The opening already assumes they have made most of the approach.
There is no preliminary bombardment in this run.

## Where to look

Choose a collection, click a cluster on the atlas or search for a place.
The search ignores accents. It also recognises campaign names and terms
such as `WW1`, `WW2` and `ACW`. A row with **2 setups** or **3 setups**
lets you compare arrangements using the same seed. Selecting the row starts
the first setup. Open its setup menu to choose another.

| Collection | New actions | What a run covers |
|---|---:|---|
| [Peninsular War](http://127.0.0.1:8765/?campaign=Peninsular+War) | 16 | Infantry on a crest, in a village or at a breach, 1808–1814 |
| [American Civil War](http://127.0.0.1:8765/?campaign=American+Civil+War) | 40 | Local infantry actions from First Manassas to Sailor’s Creek |
| [Russo-Japanese War](http://127.0.0.1:8765/?campaign=Russo-Japanese+War) | 5 | Infantry approaches and defended positions in 1904 |
| First World War | 22 | East Prussia, Fromelles, the [Somme](http://127.0.0.1:8765/?campaign=Somme+%C2%B7+1916), Ypres, Sinai and Palestine |
| [Winter War](http://127.0.0.1:8765/?campaign=Winter+War) | 6 | Finnish and Soviet groups in snow and forest |
| [Battle of France](http://127.0.0.1:8765/?campaign=Battle+of+France) | 7 | Armour and gun positions in May and June 1940 |
| Pacific and Aleutian campaigns | 11 | Patrols and local attacks in Papua, [Guadalcanal](http://127.0.0.1:8765/?campaign=Guadalcanal), New Georgia and Attu |
| Western Europe and Italy, 1943–1945 | 23 | US, British and Canadian actions, including [Normandy](http://127.0.0.1:8765/?campaign=Normandy) and the Ardennes |
| [October War](http://127.0.0.1:8765/?campaign=October+War) | 9 | Local armour and infantry encounters in the Golan and Sinai |
| [Falklands War](http://127.0.0.1:8765/?campaign=Falklands+War) | 6 | Infantry across the approaches to defended ground |
| [Gulf War](http://127.0.0.1:8765/?campaign=Gulf+War) | 3 | Short segments of armoured encounters in February 1991 |

The counts exclude older scenarios in the same collections. A pack name
such as `1944` identifies the equipment and behaviour tables. Always read
the date attached to the action.

## How much weight to give the results

Each action has a **Historical source** link. The scope beside it lists
important omissions. During a run, open **Details** for the same note.
The simulator works offline. Following a source opens the original external
site. Source material can be in the language of the participants.

- The accounts establish the setting. Local strength, frontages, timing,
  fields of view, weather, objectives and end rules are estimates. The
  sources do not establish a probability of victory.
- The pin locates the engagement approximately. On 108 maps the terrain is
  schematic. The other 40 have sampled modern heights, described below.
  Buildings, obstacles and cover on all 148 are estimates.
- Role and unit names can be more specific than the equipment tables.
  For example, Canadian sections can use a British organisation, and a
  Centurion can represent a different Israeli tank in Sinai. Check the scope.
- A unit's opening estimate expresses a part of its briefing. Its members
  have to observe, receive or infer the rest. **Belief** follows the chosen
  observer. The catalogue and its historical notes are spectator information.
- A run can end before its listed duration. A time limit simply ends this
  slice. A local success or failure says little about the outcome of the
  larger battle.

All 148 entries have `status = "wip"`. They are available to play. They add
no new calibration bands and stay outside the default ready-only registry.
See [scenario authoring](11-scenario-authoring.md) and the
[historical review](research/review/README.md) for the distinction between
an executable case and an independently checked historical comparison.

## The Civil War ground and formations

The [National Park Service battle index](https://www.nps.gov/subjects/civilwar/search-battles.htm)
and its [machine-readable battle records](https://acw-battle-data.readthedocs.io/en/latest/resources/nps_battles.html)
supply the battle codes in the scenario headers. Each file links an account
of the particular action from the National Park Service, American Battlefield
Trust or North Carolina Historic Sites.

The [terrain files](../data/eras/1863/terrain) give the centre, rotation,
grid spacing, height reference and a command to repeat each crop with
[`tools/dem-crop`](../tools/dem-crop). The source is the Skadi distribution
of [Mapzen Terrain Tiles on AWS](https://registry.opendata.aws/terrain-tiles/).
The HGT tile name in the header follows SRTM conventions. The distribution
merges multiple datasets, including the [USGS National Elevation Dataset](https://www.usgs.gov/publications/national-elevation-dataset)
in the United States. Credit for US 3DEP, NED and SRTM elevation data goes to
the US Geological Survey. See the [terrain project credits](https://github.com/tilezen/joerd/blob/master/docs/attribution.md).

Read the sampled ground as a broad slope. Over short distances, grading,
road cuts, changing river courses and construction since the battle may
dominate the original relief. Be especially cautious with urban ground such
as Atlanta. Interpolation to a finer grid adds no new surveyed detail. The
sun follows the estimated local hour using a longitude-based offset.

The [line organisations](../data/eras/1863/org/line.toml) use 15 people per
company and one officer per wing. Each person occupies space, sees, fires
and can become a casualty individually. The reduced headcounts change the
width, density and fire of the line. The [1863 pack](25-acw-1863.md)
supplies Springfield and Enfield rifles through the entire period, even
in early actions where the mix would have differed. Each scenario gives
the wings their own names and orders.
