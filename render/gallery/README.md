# Replay gallery

The replays the viewer's browser lists (`render/index.html`, key `G`). The JSON files here are
generated and not committed. Regenerate them from the repository root:

```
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

To view, serve `render/` over HTTP (the page fetches the files) and open `index.html`:

```
python3 -m http.server --bind 127.0.0.1 --directory render 8000
```

`?replay=gallery/<file>` opens one replay directly (the tagged name, from `index.json`); `?gallery=<url>` points the browser at
another manifest.

See [watch from a laptop](../../README.md#watch-from-a-laptop) for the SSH command.

## Take the gallery offline

Run one of these from the repository root. The first two need a generated
gallery. The last command works in a fresh checkout.

```sh
python3 tools/viewer-offline --all --out /tmp/vera-bella.html
python3 tools/viewer-offline --simulated --out /tmp/vera-bella-live.html
python3 tools/viewer-offline --manifest render/examples/index.json --all --out /tmp/exercises.html
```

Open the HTML file on your own computer in Chrome or another recent browser
with WebGL 2. It contains the main viewer, catalogue, textures and camera
cues. **G** opens the gallery. The run marked as featured opens first when
included. To choose the first run, give its exact `file` name before the flag.
For a smaller selection, list just the desired filenames in order.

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
and the # buttons in a row select different seeds.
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

The rotating gold arrow and a slight dip in close-up show a recorded reload.
The arrow does not measure progress. Crowded views keep the label on the
selected or hovered person. A stationary prone figure may be drawn along a
wall to reduce clipping. These cues leave the recorded state unchanged.

### El Firdan historical map study

Open `?scene=el-firdan-1973` or select **History → 1973 → El Firdan**.
The viewer adds this entry to galleries containing the 1973 pack. A direct
link works independently of the generated recordings. Use `&view=doctrine`
for the historical background, `&view=sources` for the references or
`&t=64&play=0` to pause on the first attack. The time parameter measures
reading time in seconds. The seven chapters cover 6–8 October at 16 seconds
per chapter. Select any chapter to pause there.

The sequence in `render/js/firdan.js` follows the published chronology of
George W. Gawrych, with the references and timing differences listed in
Sources. The symbols and shaded areas in `render/js/canal.js` illustrate
the account. Their positions are schematic. The study has no simulation
seed, personnel records, measured tracks or computed combat results.
