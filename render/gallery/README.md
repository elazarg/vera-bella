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
