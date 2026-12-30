# Crossings in the viewer

[Remagen](http://127.0.0.1:8765/?scene=remagen-span&seed=1) opens over the
west end of the bridge. Leave the camera on the squad as it moves. Zoom
in through the towers and then pull back to see both files. Use **J** to
see the whole crossing without the overhead beams.

## What the simulation supplies

The [bridge record](../render/SCHEMA.md) gives the centre of each landing
and a traversable width. Land and water use a shared height grid. The
viewer fits the deck to the higher edge of each landing, adds a shallow
crown on fixed spans, and puts the people and vehicles on that surface.
Their horizontal positions and the width of the crossing still come from
the run. Crossings remain visible in older recordings with bridge records.

The viewer draws the railings, piers, beams, boards and pontoon hulls.
These details cast shadows but provide no additional cover. A dark area
behind a girder does not mean the simulation has blocked a sight line.
The observer, movement and combat models still use the original terrain,
including the recorded masonry walls. The reconstruction has no demolition,
damage or load model for the bridge.

## Choices by site

* **Remagen.** The [US Army account](https://www.ibiblio.org/hyperwar/USA/USA-E-Last/USA-E-Last-11.html)
  describes planking over the railway and the towers. The through trusses
  and arch follow the silhouette in [this photograph](https://commons.wikimedia.org/wiki/File:Ludendorff_Bridge_at_Remagen.jpg).
  The central section uses the [reported 156 m span](https://de.wikipedia.org/wiki/Ludendorff-Br%C3%BCcke)
  within the scenario's 326 m deck. The tower footprints stay rectangular
  to match the scenario walls. The sketch puts the river and banks at the
  same elevation. The viewer lowers the Rhine four metres in its own copy
  of the grid to show clearance below the deck. That drop is a display
  choice. The pier dimensions, cross-bracing, wear and fittings are estimates.
* **El Firdan.** Both setups show the same 6.5 m crossing. A level landing
  extends across one terrain cell at either end before the ramp descends to
  the floating sections. The [scenario notes](65-el-firdan-1973.md)
  explain the uncertainty about crossing point, type and width. The
  floating construction and its dimensions are illustrative.
* **Other crossings.** The Côa and Vitoria use low masonry parapets, the
  Auja a timber surface. The other sites use a plain road deck and rails.
  These conventions distinguish surfaces at viewing distance. They are
  provisional pending individual surveys.

Run `node tools/test-bridges.mjs` to check clearances, joins, grades, tower
caps and agreement between displayed contact height and the mesh vertices.
