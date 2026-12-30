# Simulations and recordings

### Run any local scenario

Use `tools/watch` and open the [live simulator](http://127.0.0.1:8765/)
or [all scenarios](http://127.0.0.1:8765/?library=all). See
[the build instructions](../LIVE.md#full-local-simulator). **G** opens the
scenario list. Choose a scenario to start with a fresh seed or enter one
in its details. The simulator runs from the beginning at 1×. **Details**
lets you restart the current seed. **New run** chooses another.

The default camera is an aerial perspective. Drag to pan, right-drag
to turn or tilt and scroll to change scale. **J** switches between the
aerial view and the tactical map. **M** toggles markers, **U** the
interface and **F** follows a selection. The aerial surfaces, shadows,
dust and tracks are rendering effects. They do not change visibility,
cover, movement or combat in the simulation. See [material credits](../textures/README.md).

### Start without building the simulator

From the repository root, start a loopback server.

```sh
python3 -m http.server --bind 127.0.0.1 --directory render 8000
```

Open [the viewer](http://127.0.0.1:8000/) and select a scenario on the map
or from the list. A new checkout includes [a starter library](../examples/starter.json).
**/** focuses search. Try `brecourt` without the accent, then select one of
the two seeds. The starter groups 33 recordings under 26 listings, including
separate training variants.

For a guided recording, choose a starting moment before you open the run.
**Beginning** plays from zero. Other choices open the view and time in
the label. **Montcornet** has five seeds. Choose **Seed 3** and **Knockout**
to see who was still aboard the vehicle. Changing the seed changes the list
of moments. A pair of recordings with the same cues has a play button for
each seed. On a narrow screen, use the category menu to switch collections.

At startup a generated `gallery/index.json` takes priority. If it is absent,
a standalone `render/replay.json` can still open automatically. The starter
library is the fallback. Use [the starter link](http://127.0.0.1:8000/?gallery=examples/starter.json)
to choose it explicitly. A broken manifest or a missing named run produces
a message. Correct the link or drop a recording on the page.

`tools/starter-gallery --rb PATH` re-records the curated runs from the
selected binary and combines them with the existing exercises. Run this only
when refreshing the tracked examples. After any change, check the cues in
each seed, run `tools/check --quick --browser` and inspect the manifest diff.
Each entry carries its own build, pack and recording options when available.
Different exercises can come from different revisions.

### Generate a gallery

Recordings in `render/gallery` are generated and ignored by Git. To create a
gallery on a shared checkout, run the following from the repository root.

```sh
tools/rbq run -q -- gallery --out $PWD/render/gallery
```

Set `RB_WIP=1` when generating a gallery that includes unfinished exercises such as
`drill-team-patient-transfer`. Open that drill at `/?scene=drill-team-patient-transfer`.
For a release with curated opening views and films, stage the existing gallery directly.
Regenerating it from the scenario registry drops manual edits to the manifest.
When copying camera cues across builds, check them in the viewer. In the
gallery built from `aa5c21317320`, both `ridge-open` and `ridge-outcrop`
frame the groups at 113 seconds with `x=100`, `y=177`, `zoom=27`. The
previous centre at (68, 48) showed empty ground.

This writes one replay per run and the manifest `index.json` (format: `render/SCHEMA.md`,
"Gallery manifest"), about 45 MB in all. It covers every registry scenario (the battles and
vignettes with 2 seeds each), every close-combat exercise and training drill (1 seed each), and
one drill under umpire casualties. Options: `--runs-per N` seeds per battle, `--seed0 N` first
seed, `--hz N` track rate, `--thin S` quiet-stretch sampling, and the usual variant flags
(`--us-green`, `--pack DIR`, ...).

Most entries of the published gallery are not recordings. An entry with `live` and `sim` is
simulated in the page by the engine in `render/sim/` (`render/LIVE.md`, "Any scenario"); only
its saved points, `<stem>.<seconds>.snap.json`, are files here. `tools/gallery-live.mjs publish`
puts those entries into `index.json` in place of the recordings of the same runs and keeps the
recordings of the runs that are too slow to simulate (the large close-order battles, Valley of
Tears). A refresh by `rb gallery` writes an index of recordings only: run
`tools/gallery-live.mjs publish` again after it. A recording made alone (`rb gallery --one
STEM`, as `tools/gallery` does for each job) is added with its manifest line: `publish
--entries FILE`.

Each refresh is a generation. Replay files carry its tag (`bocage-s1.g<tag>.json`), and
`index.json` is swapped in one rename only after every pack has succeeded. A failed refresh
leaves the previous index and its files intact. The previous generation is kept readable while
it may be in use; older ones and leftovers of failed refreshes are removed at the next publish.
Untagged files from the old layout are never removed automatically. Don't run two refreshes into
one directory at once. To publish or copy the gallery, take `index.json` and the files its entries
list. For each entry, copy its `parts` in manifest order when present, or its `file` otherwise.
Each part holds a consecutive byte range of the replay. The viewer joins those bytes before
parsing the JSON. Include each linked `film.file` relative to the gallery directory.
`tools/viewer-stage` copies shared films once, intact, before the index. A missing or
oversized film stops staging. Check the staged replays with
`tools/replay-audit DIR/gallery/index.json --source-dir render/gallery`.

`?replay=gallery/<file>` opens a tagged file from the manifest.
`?gallery=<url>` selects another manifest. `?scene=<scenario>&seed=<number>`
selects a run by name. Add `&chapter=0` to start on the first cue after
the opening, or `&chapter=-1` for the beginning. For example, [open the
knockout in seed 3](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=3&chapter=0&play=0).
For recordings with more than five chapter cues, **Other moments** lists
them during playback. The same scenario and seed can produce a different
result after the gallery changes. Keep the original recording for research.

See [watch from a laptop](../../README.md#watch-from-a-laptop) for the SSH command.

## Take the gallery offline

Run one of these from the repository root. The first uses the local gallery
when present and the starter otherwise. The second requires a generated
gallery with live entries. The last two work on a fresh checkout.

```sh
python3 tools/viewer-offline --all --out /tmp/vera-bella.html
python3 tools/viewer-offline --simulated --out /tmp/vera-bella-live.html
python3 tools/viewer-offline --manifest render/examples/starter.json --all --out /tmp/starter.html
python3 tools/viewer-offline --manifest render/examples/index.json --all --out /tmp/exercises.html
```

Open the HTML file on your own computer in Chrome or another recent browser
with WebGL 2. It contains the main viewer, catalogue, textures and camera
cues. **G** opens the gallery. A historical catalogue opens on the atlas
with the featured run selected. To export a smaller selection, list just
the desired `file` names in order.

`--all` includes recordings, which can make the file large. `--simulated`
includes the entries that run the [WebAssembly engine](../LIVE.md) on
your computer. Live entries use the engine and packs in `../sim/` relative
to the manifest. The exporter checks the engine digest and includes each
required pack once. It uses the gallery's existing build, which may be
older than your checkout. The worker recreates checkpoints locally, so a
first jump forward can take time. Linked films are omitted in both modes.
To check the exporter, run `python3 -B tools/test_viewer_stage.py`.

## Browsing and playback

The main viewer opens its historical catalogue before starting the renderer.
The map uses approximate localities in `render/js/atlas.js` and public domain
[Natural Earth land outlines](https://www.naturalearthdata.com/downloads/10m-physical-vectors/10m-land/).
The year slider steps through years with scenarios. The ruler below it
spaces years by elapsed time. Select a range to expand it or an individual
year to filter the scenarios. Fit restores the complete scale without
changing the selected year. A numbered map marker groups nearby scenarios,
and the preview offers the available seeds for the selected scenario.
Scroll, pinch or use the + and − buttons to zoom. Drag to pan. Fit restores
the current selection. With the map focused, use +, −, the arrow keys and 0.

In the viewer, **Quality → Smoke & haze** defaults to Symbolic. The wash
and strokes indicate approximate cloud locations with a cap on opacity.
Full effects restores particle clouds, and Hidden removes the atmospheric
overlay. The corresponding URL values are `smoke=1`, `smoke=2` and `smoke=0`.
All three display the same underlying simulation.

After generating or publishing a local gallery, run these from the repository root.

```
node tools/viewer-pages.mjs
node tools/test-viewer-pages.mjs
```

The first command adds a `pages` index to recordings of at least 1 MB. A shared
gzip file holds terrain and events, and independent gzip files hold intervals
of position and observation data. Keep the original recording beside them for
fallback and exports. The second command compares the decoded tracks against
the originals. Offline and capped-file exports use their existing transports.

Action playback keeps 15 seconds before and 45 seconds after logged activity.
It skips gaps of at least a minute between these intervals. For simulations
it uses only the currently available window and leaves time for an unseen event.
A pause at the end of the action can be resumed with Play. Seeking manually
switches to full playback. Full run starts at zero. Neither mode changes the
simulation result. A live run at its time limit can be rerun from the same seed
with twice the limit. This starts a new simulation and its outcome may differ.

### Inspecting a replay

Scroll or pinch on the timeline to zoom around a time. The + and − controls
zoom around the playhead when it is visible. Drag the bottom strip to move the
visible interval, or Shift-drag the upper track. The magnification button shows
the whole run again. With the timeline focused, use +, −, 0, arrows to seek,
and Shift with arrows to pan. The closest view spans two seconds.

Playback uses elapsed foreground time. Pausing, opening the library, hiding
the tab or waiting for data stops the clock. Slow rendering can skip visual
frames. Movement speed in the inspector comes from distance between recorded
positions. The T key switches between true scale and enlarged figures.

### Trace one person

Press **R**. Filter by side and state, then search by weapon, unit, name
or a number such as `#8`. Each underlined count on the map opens the
corresponding list. The clock stops while the roster is open. If you have
switched to **Belief**, return to the full map before opening the roster.

At Brécourt, pause seed 1 at 2:25. Select **2 prisoners** on the German
side. #17 surrendered at 1:44. #16 was taken by #10 at 2:25. Select
**#10** under **Prisoner event** to inspect the captor. Rewind across
the event to see how the count changes. In older recordings the viewer
may know someone became a prisoner without knowing how.

Selecting a person follows them. The **Path** tab measures the last 1, 5
or 15 minutes through the current time. **Fit path** frames the route.
Choose the start of the path or the longest stay to jump back, paused.
Scrolling or pinching on the map changes the view independently of the timeline.

* Path length sums horizontal distances between available samples.
  Displacement joins the two endpoints. The area readout shows the width
  and height of the rectangle enclosing the samples in map coordinates.
* A stay means unchanged sampled coordinates. A short trip between keys
  may be invisible. For a measurement on every simulation tick, use
  `rb chronology --scenario brecourt --seed 1 --limit 240 --travel-from 0`.
  Add `--motion-of 8` to see the changes in one person's goal, position,
  order and most recent stated reason. Aboard a vehicle, the person's
  travel includes the movement of that vehicle.
* The trace stops at missing positions, waits for arrivals and covers only
  the current interval of a paged replay or live simulation. Belief mode
  hides the measured route. A passenger in the airlift exercise has a
  separate service record.
* **Compare paths** offers other complete recordings with matching scenario,
  variant, build, pack hash and simulation options except seed. The viewer
  checks the selected person's identity and requires the same time interval
  before drawing the dashed alternative. This is a comparison of recorded
  behaviour. A shared name alone cannot establish the same experiment.

If the recording reports a death or a vehicle knockout, the path panel
shows the time once the clock reaches it. Click the time to pause both paths
at that instant. Each label identifies the seed it comes from. A flat stretch
alone cannot tell you why someone stopped.

[Compare Rifleman 8 at four minutes](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=brecourt&seed=1&t=240&sel=8&tab=path&trail=300&compare=2&play=0).
**Copy view** captures a paused link, including the selected run, time, camera
and inspector. A recipient needs access to the same recordings on that server.
Local files and live runs have no shareable recording URL.

For a large local recording with change-only tracks, the viewer keeps the
original samples and expands a window of about 96 MiB of position data at
a time. The original file, events and scene need additional memory. On a
server use `tools/viewer-pages.mjs` to reduce the initial download as well.

The rotating gold arrow and a slight dip in close-up show a recorded reload.
The arrow does not measure progress. Crowded views keep the label on the
selected or hovered person. A stationary prone figure may be drawn along a
wall to reduce clipping. These cues leave the recorded state unchanged.

### Follow a vehicle

Select a nonzero **vehicles knocked out** count to see the losses for
one side at the current time. On the roster, change **Knocked out** to
**Still fielded** to inspect the other vehicles. Practice targets form a
separate group.

Press **R** and choose **Vehicles**. Search by name, model, side or platform
number. Person and platform numbers refer to separate rosters. **State** shows
the selected vehicle at the current time. Open **Hits** and choose a timestamp
to pause on that impact. After 200 detailed records a new recording continues
to count strikes and perforations. Location marks stop at 200. A plus sign on
an older count means there could be further hits.

In Montcornet [visit the knockout of 2e Cie 1](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=3&t=1262.1&veh=18&followVeh=18&zoom=15&play=0).
**Knockout** shows the rule, number of perforations and occupants at the
instant of the decision. Select a crew number to see the person. Play for
another 20 seconds and compare **Crew** with **Knockout**. The driver has
left. Older recordings may have only the position samples and event log.

[Compare 2e Cie 9 at eight minutes](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=16&t=480&veh=26&tab=path&trail=300&compare=2&play=0).
The **Path** tools use the vehicle's one-second samples. They keep counting
time if the vehicle stops. The broken line belongs to the other seed.
The viewer checks platform slot, name, type, side, class and target status
as well as the experiment. The [Montcornet study](../../docs/research/montcornet/README.md)
explains how to follow any of 28 seeds from its measurements to the replay.

### El Firdan historical background

Select **El Firdan** and choose **With missile teams** or **Without missile
teams** in the same entry. Each option starts its own simulation.
Open **Historical background** in the details or during the simulation. The map and reading guide open
over the current view. Close the guide to resume at the same instant.
A [direct link](http://127.0.0.1:8765/?background=el-firdan) opens the
background independently. Older `?scene=el-firdan-1973` bookmarks still work.
Use `&view=doctrine`
for the historical background, `&view=sources` for the references or
`&t=64&play=0` to pause on the first attack. The time parameter measures
reading time in seconds. The seven chapters cover 6–8 October at 16 seconds
per chapter. Select any chapter to pause there.

The sequence in `render/js/firdan.js` follows the published chronology of
George W. Gawrych, with the references and timing differences listed in
Sources. The symbols and shaded areas in `render/js/canal.js` illustrate
the account. Their positions are schematic. The study has no simulation
seed, personnel records, measured tracks or computed combat results.
