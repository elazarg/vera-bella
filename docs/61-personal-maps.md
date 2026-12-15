# 61. What can a late arrival know?

15 December 2026 · Engine `50ac388` · [Project review](59-project-review.md) · [Starting positions](60-briefings.md) · [Authoring](11-scenario-authoring.md#2-template)

Put a temporary partition in an empty room. One person sees it and leaves. Take it down before a second person arrives. The first person should still expect a partition. The second should have exactly the same map as someone who entered a room that was empty all along.

There were two ways to get this wrong. The first implementation required each person to learn every earlier edit, in order. A change in another room could prevent them seeing the partition in front of them. Allowing independent observations fixed that problem, but it left a clue for the late arrival. The room was empty and the map's two counters both read 2. The reader could infer two unseen changes.

**Advance the counters when the reader's own map changes.** A visit to an empty room now leaves both at zero. When the witness returns, the two people agree on the layout and can still have different memories of it.

## What the author chooses

Set `believed_maps = true` in the existing `[map]` table to use personal maps. The default gives controllers the current terrain. None of the 115 reviewed scenario files opted in. The [starting position briefing](60-briefings.md) is a separate choice.

| Source | What reaches the person |
|---|---|
| Setup | Everyone starts with the same exact layout, including openings made after placing the roster. |
| Direct observation | The person's map incorporates the changes they can perceive. They can learn about a location on a later visit. |
| A report describing a path | The existing report handler records the endpoints and width as understood, with the receipt time. The listener gets no access to the speaker's map. |

A report can coexist with a later observation that contradicts it. The exercise below places a partition across a reported path. Both records survive the visit. Deciding how to act on that disagreement remains a separate question.

## Paired checks

The [observation tests](../crates/sim/tests/observations.rs) use the people and ground from the [relay](../data/eras/1944/scenarios/relay2.toml). A small controller records its map, both version counters, the length of the exposed history and its requested actions. The tests change one fact at a time.

| Change between runs | What the test requires |
|---|---|
| Add a distant partition before building and resizing a nearby one. | Both readers see the nearby partition grow from 4 m to 5 m. Only after visiting the other site does one request a stop. |
| The speaker learns of a second partition while a report travels from 0 to 1 s. | The listener's first three records match. The same claim arrives at 1 s in both runs. On visiting, the listener sees the actual partitions and retains the claim. |
| Add and remove a partition before the newcomer arrives. | The newcomer sees an empty map with counters (0, 0). A subsequent lasting addition gives (1, 1) in both runs. The absent witness remembers the partition until returning, then sees an empty map with (2, 2). |
| Remove a starting partition. In one run also put it at a distant site. | The person at the old site sees an empty space in both runs. The person at the new site retains the old location from the briefing. Each updates the other location on visiting it. |
| Put two doors in the authored layout, one at each stage of setup. | Both doors belong to the starting layout. A later distant change is the first private edit. |

The first two checks failed against `e13c574`. At `8da47f9` both passed, and the third check reproduced the counter leak. Before the second fix the newcomer read (2, 2) on arrival and (3, 3) after the lasting addition. The comparison also checks the next change because a delayed jump would reveal the same information.

**Represent a relocation with two local edits.** In the fourth check we used `remove_wall` at the old site and `add_wall` at the destination. In a separate trial we replaced the coordinates in a single `alter_wall` call. That failed the first check at the old site. An in-place edit has one observation point, so it gave the person there the new location as well. The API still permits this mistake. Seeing a similar partition elsewhere also gives no proof that it is the same object.

## Representation and cost

The [observer](../crates/core/src/terrain/history.rs) keeps a single starting feature set and an ordered record of edits. When a reader learns an earlier edit late, reconstruction applies the selected edits in their original order. A spatial operation acts on the reader's own geometry. Seeing one door in a long partition cannot copy a distant door from the world's version of the same partition. An arbitrary caller's edit function runs once. The observer records the affected values for later reconstruction.

[Personal maps](../crates/core/src/believed.rs) carry neither the observer's history nor its private damage records. The observer tracks selected edits with a bit set per person. It reconstructs once per distinct transition in an update and retains only active maps. People can share a result when their selected edits and both personal revision counts agree. Equal numbers of observations alone are insufficient.

The feature counter advances once per update that changes the reader's feature lists. The sight counter advances only if the walls or excavations change. Two additions seen together therefore count as one revision. An observer can still use `Terrain::as_known(n)` to inspect the first `n` edits in the world's history. `BelievedMaps::known` counts selected edits for diagnostics, including ones whose effects cancel. Neither count is a controller input.

In a three-person test, two people saw one partition and a third saw another. The first two shared one map. After two people visited each other's sites they shared a combined map. The test checks the actual addresses of the shared buffers.

| Storage in that test | Bytes |
|---|---:|
| Height and two vegetation layers, 101 × 101 cells × 3 × 4 bytes | 122,412 |
| Additional storage for these layers with two independent deep copies | 244,824 |
| Additional cell data for the two views with shared layers | 0 |

This measures cell data only. Each distinct map still has feature lists and a wall index. The observer still scans missed edits for each active reader and replays the log for new views. The cost can grow with both the number of people and the duration of a run.

For Rust callers, the fixed terrain arrays now use [`Raster<T>`](../crates/core/src/terrain/raster.rs). Indexing and slice access work as before. Convert a vector with `.into()`. A write to a shared layer copies just that layer. The observer no longer retains a public `Change::before` snapshot per edit. The former `BelievedMaps::credit` method that granted an entire prefix of the log has been removed.

## What is still assumed

- The learner checks the site of an edit against the current scene. The tests cover temporary changes that cancel at the same site. An edit to an extended feature can still affect geometry well beyond its observation point.
- A generic replacement matches the previous feature values, checking the original position first. A missing prerequisite defers the replacement until later reconstruction. Identical overlapping features have no persistent identity to disambiguate them.
- A report retains a description and a time. The path record alone cannot tell a later reader who first made the claim, distinguish repeated sources or assess their reliability. The next useful comparison is two people giving conflicting accounts of the same ordinary place.

## Reproduction

Use the [development loop](08-dev-loop.md) in a shared checkout. In a standalone checkout, the focused tests run with the following commands.

```sh
cargo test --locked --profile fast -p rb-core --lib
cargo test --locked --profile fast -p rb-sim --test observations -- --nocapture
```

The workspace suite passed 443 tests with five benchmarks ignored. We then added the relocation test and reran all ten observation tests successfully. The Python tooling and four research suites passed 77 tests.

All eight built-in packs loaded. The [twelve briefing comparisons](60-briefings.md#reproduction) reproduced the same totals and endings across 85,428 decision points. The two [guided recordings](../render/examples/index.json) matched after excluding `meta.build`. These runs check the default settings.

With the WebAssembly engine we ran the relay at seed 1 twice. The second run enabled personal maps and added a partition with the two authored openings from the setup test. Both finished at 145 s. Restoring from 8 s and 18 s in each run reproduced the final result and the replay suffix checked by [the gallery tool](../tools/gallery-live.mjs). This checks setup and restoration. The exercises with edits during a run used native Rust.
