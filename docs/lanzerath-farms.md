# Lanzerath ridge, 16 December 1944

[Start above the village](http://127.0.0.1:8765/?scene=lanzerath-farms&seed=1)
after starting `tools/watch`. The view looks up the road towards the
pine wood. The German line nearest the road is the reserve. The camera
follows a rifleman in the second platoon behind it. Let the officers
and squads move off, then zoom in over the centre of the picture to follow
him on foot. **J** opens the map. **M** hides the markers.

## One battle, three setups

| Setup | What to compare |
|---|---|
| [Village and fence](http://127.0.0.1:8765/?scene=lanzerath-farms&seed=1) | A first estimate of the built-up village edge, yards and a stock fence on the elevation grid |
| [Elevation data](http://127.0.0.1:8765/?scene=lanzerath-real&seed=1) | A simpler village represented by vegetation on the same hillside |
| [Original terrain](http://127.0.0.1:8765/?scene=lanzerath&seed=1) | An earlier sketch with a straight road, an authored fold and the village on the opposite flank |

The catalogue puts these choices under **Lanzerath ridge**. Switch in
**Details** to keep the seed. The two elevation setups use the same 760 by
720 metre grid, road ditch, 162 people, initial formation, foxholes, orders
and 30-minute limit. The original sketch uses a different coordinate frame.
All three portray part of the fighting. None represents the whole day.

All three now [fit the German line squads to their frontage](11-scenario-authoring.md#fitting-a-platoon-on-a-narrow-front).
Previously a ten-man line spanned 54 metres in a 46.7 metre strip, and two
neighbours could start on top of one another. The change leaves the individual
foxholes and headquarters alone. Earlier runs of either older setup used the
old spacing, so even the same seed can now play out differently.

## Evidence and estimates

The [ground study](34-real-ground.md#5-lanzerath-ridge-16-december-1944)
records the SRTM heights, alignment to the N626 and two changes to German
fire positions. The new [scenario](../data/eras/1944/scenarios/lanzerath-farms.toml)
keeps those changes. See also the [source register](03-sources-and-vignettes.md#v1-lanzerath-ridge-16-december-1944)
and the US Army's [account of the platoon](https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/spiller.pdf#page=181).

- An [account of the position](https://warfarehistorynetwork.com/article/394th-ir-platoon-lanzerath-battle-of-the-bulge/)
  describes a wire fence crossing the pasture. The simulated fence lies
  roughly halfway between the road and the platoon. Its endpoints, the
  0.85 m crossing strip and the crossing speed of 0.45 m/s are estimates.
  It delays a crossing without providing ballistic cover. There is no
  special entanglement model here.
- The [modern municipal map](https://buellingen.be/wp-content/uploads/2022/03/karte_lanzerath_WEB.pdf)
  helped orient the lanes. The 21 houses, sheds and barns stand for the
  village edge. All footprints, materials, doors, orchards and garden
  hedges are estimates. No surviving building is identified. The walls,
  openings and vegetation are part of the simulated ground.
- The viewer fits a roof to each closed rectangle. A low sill marks a
  window. The other openings lead to footpaths through the village. The
  ground stays at its original height under each roof and loses its snow
  cover. Timber frames and shutters sit on either side of the openings,
  leaving the simulated lines of sight clear. Chimneys on the taller
  buildings, worn snow on the roof slopes, old footpaths, post spacing
  and individual trees are visual estimates. The simulation gives observers
  no information about movements from the marks in the snow.

## Running the comparison

```sh
for scenario in lanzerath-real lanzerath-farms
do
  target/release/rb run --pack data/eras/1944 --scenario "$scenario" --seed 1 --limit 1800
done
```

In browser-engine runs for seeds 1, 2 and 3, the defenders held for
30 minutes in both elevation setups. Counting each attacker once at his
first observed crossing towards the ridge between the two fence endpoints,
0, 2 and 1 crossed in the village setup. On the simpler hillside, 4 crossed
the same imaginary line in each run. This small check shows that men can get
through. It does not estimate the odds of a successful attack.

The earlier [recorded comparison](34-real-ground.md#63-lanzerath-ridge-first-and-second-result-8-runs-each-30-min)
still belongs to the two older setups. The new setup changes several
features together, so differences cannot be attributed to the fence alone.
