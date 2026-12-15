# 62. Two voices, how many witnesses?

15 December 2026 · Engine `b1c454e` · [Project review](59-project-review.md) · [Personal maps](61-personal-maps.md) · [Exercise code](../crates/harness/src/cmd/witnesses.rs)

Two people say that a place is blocked. Did they both see it, or did one repeat what the other said? The [listener](../crates/harness/src/cmd/witnesses.rs) can give a different answer even when the descriptions, observation times, speakers and delivery times all match.

## Try the three runs

Use the [development loop](08-dev-loop.md) on a shared checkout. On a standalone checkout with a built `rb` on the path, run the following commands. Open the last file in a browser. It works offline.

```sh
rb witnesses --seed 1
rb witnesses --seed 1 --json > witnesses.json
rb witnesses --seed 1 --html > witnesses.html
```

The exercise borrows the three people and ground from [the relay](../data/eras/1944/scenarios/relay2.toml). It enables personal maps and seats three exercise controllers. A and B stand near a movable partition. A screen separates them from C, who can hear both speakers. C's own map never shows the partition.

A speaks first. B and C hear A at 3.5 s. B then speaks and C hears B at 7 s. In each run B hears C's reply at 9.5 s. The exercise uses the engine's ordinary speech and perception steps. The controller rule is an experimenter's choice. C acknowledges two agreeing named witnesses and otherwise asks B to repeat.

| Run | What B reports | Named witnesses in C's memory | C's reply at 7 s |
|---|---|---|---|
| One account repeated | A saw the site blocked at 0 s. | A | Repeat requested |
| Two observations | B saw the site blocked at 0 s. | A and B | Acknowledged |
| A second look | B saw the site clear at 3.5 s. | A and B | Repeat requested |

**The first pair isolates attribution.** Both A and B can see the partition in both runs. Only B's choice of whose account to report changes. C has two speakers in either case. Hearing B quote A gives C no evidence of what B saw personally.

**In the last run both reports are accurate.** A sees the partition at 0 s. We remove it at 2 s, while A is speaking. When C hears A at 3.5 s, A's information is already out of date. B checks again and reports the empty site. A conflict about the current state can arise from an ordinary change over time. An observer can verify the removal. C has only the two accounts.

The request to repeat illustrates a limitation of this response rule. Hearing the same message more clearly could help with missing words. Learning whether the site has changed again calls for another observation. The exercise ends before either speaker responds further.

## What survives a relay

A [place claim](../crates/core/src/belief/places.rs) describes an exact point as clear or blocked. The speaker may name a witness and observation time. Someone repeating a claim can quote the description and attribution that reached them. They cannot retrieve the original message from a controller's receipt. The listener keeps the account apart from direct [map observations](../crates/core/src/believed.rs).

| Field in the listener's account | Where it comes from |
|---|---|
| Point, description, named witness and observation time if present | Words as understood |
| Speaker and send time | The recognizable [message header](../crates/core/src/c2.rs) for this transmission |
| Receipt time and reception quality | This listener's delivery |

The [speech model](../crates/comms/src/lib.rs) uses seven words for a place claim with a source and four without. These are exercise estimates. On partial reception it loses the name and observation time together. The description can travel farther without attribution. A subsequent clear delivery cannot restore the missing name. A garbled place report has no intelligible state and contributes no account to place memory.

The [belief update](../crates/senses/src/integrate.rs) uses the receipt. At a given point, the most recent observation by each named witness replaces that witness's earlier descriptions, even when an older account arrives later. Different speakers quoting the same observation remain visible. An exact repeat by one speaker updates a single entry. Contradictory versions attributed to one witness at the same time count once as disputed. An unnamed account can update that speaker's previous unnamed account and contributes zero named witnesses.

The JSON export includes the seed as a decimal string, build and pack identity, then one record per run. Person numbers 0, 1 and 2 correspond to A, B and C. Times are in simulated seconds. `removed` is the exercise author's intervention. `accounts` and the witness counts come from C's memory. `reply.at` is the controller's request time and `reply.delivered` comes from the reception event. The offline page embeds the same data. It never recomputes the listener's decision.

## Scope and checks

- The new `Report::Place` is available to controllers. Existing scenarios and controllers retain their previous behavior. The earlier path description and its handler are unchanged. No scenario category enters the reporting rule.
- A name is an attribution. The simulator does not certify independence, truth or reliability. It retains the named source and last speaker. Intermediate speakers, unknown observation times for named witnesses, uncertain coordinates and forgetting remain open questions.
- On the tested 64-bit native build an empty `PlaceReports` occupies 24 bytes in each belief and allocates no entries. Each stored `Account` occupies 72 bytes before spare vector capacity. Distinct places and speakers can grow memory over a long run. The exercise does not measure process memory or throughput.
- The [memory tests](../crates/core/src/belief/places.rs) cover delayed corrections, conflicting retellings, different sites and invalid times. The [communication test](../crates/comms/src/tests.rs) repeats an incomplete account clearly. The [delivery test](../crates/sim/tests/observations.rs) varies the original description and witness while holding the receipt fixed. The [command test](../crates/harness/tests/comparison_inputs.rs) checks both replies and the exported data.
- The three runs agreed across seeds 1, 2, 3, 4, 12 and 18446744073709551615. Here the last seed also checks that the export preserves all 64 bits. These are software controls. The scripted rule and word counts have no historical validation.

The native workspace passed 451 tests with five benchmarks ignored. The Python suites passed 77 tests. All eight packs loaded. The [briefing comparisons](60-briefings.md#reproduction) reproduced the earlier totals and endings across 85,428 decisions. Both guided replays matched apart from the build identifier. The WebAssembly engine restored the relay from 8 and 18 s and the practice transfer from 4 and 15 s. Each restored run matched the uninterrupted result and replay suffix.

## Next comparison

Let C ask for a repeat or a fresh look before a deadline. Vary the time of a change independently of the message delay. Count wrong decisions, unanswered requests and time spent waiting. Compare versions with and without spoken attribution to measure when it pays to spend extra time naming a witness.
