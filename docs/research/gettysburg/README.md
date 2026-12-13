# Little Round Top | Movement replay

This is a single experimental run of the existing [1863 scenario](../../../data/eras/1863/scenarios/little-round-top-1863-real.toml) on [reconstructed ground](../../34-real-ground.md). It uses the scenario's half-strength convention. The replay roster includes 174 people on one side and 290 on the other. Use the recorded counts when reading the viewer. The scenario comments give lower counts.

Seed 1 and the full 4,800 second limit were chosen before the run. The result was `TimeLimit`. The last recorded position change occurs at 63:59. The remaining 16:01 has no further positional movement. That long tail warrants a separate review of termination conditions. This run does not establish historical accuracy, generalization or an effect size for the mobility changes.

The [gallery entry](entry.json) records the post-run camera choices. The opening at 03:18 shows the hillside. The close-up at 03:32 follows person index 446. At 03:37 their packed state changes from walking to prone, down and crawling. The track moves from (280.5, 301.9) to (279.2, 302.5) metres by 04:00, about 1.4 m of net displacement. The camera at 10:25 shows a wider withdrawal. Every cue is a presentation choice made after the run.

## Reproduction

Queue job 6157 used one core, 532 CPU seconds and 329 MB peak memory. The executable at revision `b41187a` has simulation build ID `8e1513bf2445`. The main viewer with chapter support is `021a382`.

```sh
RBQ_REMOTE=none RB_WIP=1 tools/rbq run --cpus 1 --exclusive --rev b41187a -- replay --era 1863 --scenario little-round-top-1863-real --seed 1 --limit 4800 --hz 1 --thin 5 --no-legacy --out "$PWD/out/little-round-top.json"
sha256sum out/little-round-top.json
```

The decoded replay SHA-256 is `08fa02848074727074a07e6857b8e3d4a8b1af2043aaebfb536144ca3ffdef72`. The main gallery stores the recording under the entry's `file` name. Export the installed entry with

```sh
tools/viewer-offline little-round-top-1863-real-s1.g8e1513bf2445.json --out out/little-round-top.html
```
