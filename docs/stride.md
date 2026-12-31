# Infantry in motion

With `tools/watch` running, [compare two soldiers](http://127.0.0.1:8765/?scene=drill-march-us&seed=1&play=0&camera=aerial&stride=1).
The left soldier uses the original cycle. The right soldier uses the fitted cycle now used for ordinary walking and running in the viewer. Both wear the same kit and move at the same speed on a flat strip of the march terrain. The study advances its own distance clock while the underlying drill is paused.

1. Choose **Run**, **Profile** and **¼×**. At about 55% look at how the rear boot lifts and rotates as the knee bends.
2. Switch to **Walk** and **Legs & contacts**. Scrub through heel strike and toe release. The short horizontal bars indicate that the modeled sole is within 12 mm of the ground or below it. They show geometric proximity, without estimating load. Space toggles playback and the arrow keys step one sample.
3. Drag to orbit or choose **Above**. **Squad** shows ten fitted figures with staggered phases.
4. [Follow a soldier in a live march](http://127.0.0.1:8765/?scene=drill-march-us&seed=1&camera=close&sel=1&follow=1&play=1) to see the same poses driven by simulated travel.

## From markers to a boot on the ground

The idea borrowed from [London Fox](https://github.com/petergpt/london-fox) is to let observations guide the movement. The measurements come from the [OpenSim Rajagopal marker trials](https://github.com/opensim-org/opensim-models/tree/d9b05d470b1a481c222372c85b75772faf8f7792/Pipelines/Rajagopal/ExpData).
The Python fitter samples one walking stride and six running strides at 32 phases, takes the median for running, and mirrors the opposite side half a cycle later. The shoe marker heights, cycle boundaries and adaptations for this rig are estimates. The table stores heel travel, clearance, foot pitch, pelvis motion and shoulder motion.

The renderer uses distance traveled to advance the cycle. It anchors the foot during stance, allows the boot to roll, lowers the pelvis if needed and solves the knee with fixed segment lengths. Poses are cached per equipment type and interpolated between samples. Weapon handling remains procedural. These are ordinary human trials, with no measurements of soldiers carrying field equipment. The change leaves steering, collisions, prone turns, AI and simulation time untouched.

## Checks and reproduction

From the repository root, point the fitter at the ExpData directory of the linked revision.

```sh
python3 tools/fit-stride.py "$EXP_DATA" > /tmp/stride-data.js
cmp /tmp/stride-data.js render/js/stride-data.js
python3 tools/fit-stride.py "$EXP_DATA" --reference
node tools/test-stride.mjs
node tools/bench-stride.mjs
```

The reference command prints the fixture in the test. It uses the next running cycle in the same trial, starting at zero-based row 438. At 32 equally spaced phases, mean absolute error between the modeled left boot pitch and the corrected heel-to-toe marker angle was **31.4° original, 9.4° fitted**. This checks one angle for one stride from the same participant. The test also samples 1,024 phases per gait to bound sole penetration, stance drift, leg length error and discontinuities on level ground.

The benchmark needs the local viewer. It checks the pair and squad controls, warms the pose cache for six batches and measures 30 more in Chrome. Each timed batch processes 1,000 figures divided into groups of the requested size. One local run gave the following median milliseconds per group.

| Figures | Original | Fitted |
| ---: | ---: | ---: |
| 10 | 0.015 | 0.013 |
| 100 | 0.140 | 0.130 |
| 1,000 | 1.300 | 1.100 |

Both paths cost about the same at this scale. These timings cover CPU pose lookup, interpolation and batching for a single uniform with independent phases. They exclude transitions, terrain fitting, GPU upload, drawing and simulation.
