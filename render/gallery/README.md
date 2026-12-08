# Replay gallery

The replays the viewer's browser lists (`render/index.html`, key `G`). The JSON files here are
generated and not committed. Regenerate them from the repository root:

```
cargo build --release -p rb-harness
target/release/rb gallery --out render/gallery
```

This writes one replay per run and the manifest `index.json` (format: `render/SCHEMA.md`,
"Gallery manifest"), about 45 MB in all. It covers every registry scenario (the battles and
vignettes with 2 seeds each), every close-combat exercise and training drill (1 seed each), and
one drill under umpire casualties. Options: `--runs-per N` seeds per battle, `--seed0 N` first
seed, `--hz N` track rate, `--thin S` quiet-stretch sampling, and the usual variant flags
(`--us-green`, `--pack DIR`, ...). Remove old `*.json` files first if the set shrinks: files the
manifest does not list are not shown.

To view, serve `render/` over HTTP (the page fetches the files) and open `index.html`:

```
python3 -m http.server -d render 8000    # http://localhost:8000/
```

`?replay=gallery/<file>` opens one replay directly; `?gallery=<url>` points the browser at
another manifest.
