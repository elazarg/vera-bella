# Vera Bella after the battalion exercise

**[Follow-up and independent agent reviews](research/judgment/README.md)** · The three reproducible issues below have been addressed. New gameplay waits for positive reviews of behavior across multiple runs of the held-out battles. The proposed player exercise is deferred. The scoring examples and reproduction commands below describe the earlier build.

15 December 2026 · Reviewed at 81d7295 (`git show 81d7295`) · [Earlier assessment](59-project-review.md) · [Catalogue review](research/review/README.md) · [Field results](research/field/README.md)

**Vera Bella can now show how an organization keeps working while the people running it change.** Its strongest demonstration is the difference between what happened, what was reported and what the next person can act on. Its largest credibility risk is how those histories get reduced to a score.

I would spend the next cycle on the meaning of a result and the identity of a run. Then I would put a player in one existing office for one decision. I would leave the roster size and the number of eras alone for that cycle.

## Findings in priority order

### 1. High · A shortened observation can pass a historical check

I ran the same two La Fière seeds with two time budgets. The [pack](../data/eras/1944/validation.toml#L436-L448) specifies 1,800 seconds and calls the check “the bridge holds”. One second is a deliberate test of the scorer.

| Budget | Recorded stops | Reported score |
|---|---|---|
| 1 second | Both runs ended on the deadline with `TimeLimit` | 1.00, accepted |
| 1,800 seconds, as specified | Both runs ended on the deadline with `TimeLimit` | 1.00, accepted |

The [metric](../crates/harness/src/validate/battle.rs#L6-L12) takes one minus the fraction of recorded successes. [Outcome classification](../crates/sim/src/stats.rs#L107-L127) treats both `TimeLimit` and `Inactive` as non-successes. The [scenario](../data/eras/1944/scenarios/la-fiere.toml#L324-L336) has an explicit deadline. The [validation command](../crates/harness/src/validate.rs#L314-L321) lets the caller shorten it and still applies the original band.

A full window with no success can be exactly the observation an author wanted. Stopping before that window closes leaves the question unanswered unless an earlier deciding event settles it. The command already [exports the reason per seed](../crates/harness/src/validate.rs#L276-L287). Use that information in the score. Show how many seeds were decided, observed for the required period, or cut short. Keep a shorter run useful for debugging without giving it historical credit. Test an early decision, a short cutoff, a full deadline and an event exactly at the deadline.

This affects the interpretation of the only whole-outcome held-out check among the ready history and battle entries. The [archived panel](panel/heldout-71847c4.json) records a match for that check. The current two-seed comparison cannot tell us why the four archived runs ended.

### 2. High · A request for all scenarios can silently become one

On a fresh release build, `rb replay --scenario all --limit 1` and the same command naming `hedgerow` returned identical parsed documents after removing just `meta.options.scenario`. The former named Hedgerow in the replay and `all` in its options. `rb run --scenario all` also returned one result. [Run](../crates/harness/src/runner.rs#L8-L11) and [replay](../crates/harness/src/export/replay.rs#L198-L199) take index zero. [Chronology](../crates/harness/src/cmd/chronology.rs#L143-L154) correctly refuses the same request.

The reverse case also fails. `rb batch --scenario all --era 1863 --limit 1 --runs 1` panicked at [batch.rs line 14](../crates/harness/src/cmd/batch.rs#L10-L16). I reproduced it with `classical`, `1943-pacific` and `1991`. Each has an empty [default registry](../crates/sim/src/scenario.rs#L358-L365). An unscoped batch completed 24 scenarios. A separate `rb run --era 1863 --limit 1` selected the default 1944 scenario and also panicked.

Resolve a single scenario or a list before building an experiment or writing its header. Refuse ambiguous single-run requests and give a useful empty-selection message. Check that the requested identity, effective pack, recording and replay command agree. One existing clue to keep is the distinction between requested and effective options. On the transfer drill the batch text reports `lod true`, while the JSON correctly reports `false` because [drills force individual movement](../crates/sim/src/experiment.rs#L23-L29).

### 3. Medium · The independent audit accepts a contradictory loan history

The [field auditor](research/field/audit.py#L162-L175) checks the request against the borrower's accepted report and follows the borrowed crew back home. I changed a copy of the seed 1 ledger. The lender's last report before the request, written at 600 seconds and received at 610, now said the crew had already been promised. HQ still asked at 970 seconds. That contradicts the [request rule](../crates/sim/src/battalion/loan.rs#L25-L44). The audit passed. In a separate check it also accepted a duplicate of the request. Both mutations left the published summary unchanged.

The original records reproduced correctly. This is a gap in what the independent check proves. Rebuild each lender promise from acceptance time, and reconstruct the desk's latest received copy when deciding which requests were possible. Compare the ordered list of expected and recorded requests. Keep legitimate retries after a missing acknowledgement distinct from duplicating one transmission. Both mutations should fail while the untouched controls pass.

## What the simulator has earned

The [eight Rust crates](../Cargo.toml) separate world records, data loading, models, controllers, simulation and the command-line harness. The Rust workspace has no external Cargo dependencies. The [experiment loop](../crates/sim/src/experiment.rs) is a particularly valuable boundary. It gives native and browser runs a common place to apply inputs and check for an ending.

The main maintenance cost is keeping these meanings consistent across commands, custom exports, Python audits and browser displays. A small shared fixture that travels through all four would help more than another general framework. For example, carry a named arrival, a late report and an interrupted follow-up through every layer and check what the user sees.

| Area | Evidence | Boundary |
|---|---|---|
| Individual experience | The [live browser](../render/LIVE.md) can inspect a run in progress. The [listener exercise](62-witnesses.md) separates different people's accounts. | The observer can see more than a player should. [The Day Office](research/day/README.md) is the working example of restricted control and takeover. |
| Organization | The [field exercise](research/field/README.md) runs 460 staff and 56 attached people with 45 vehicles. The incoming officer can act on an outgoing officer's report and inherit a delivery already in progress. | The [service policy](../crates/sim/src/battalion/mod.rs#L352-L404) assigns duties. [Field controllers](../crates/sim/src/battalion/field/motion.rs#L16-L24) execute supplied moves. Field parties and vehicles move individually, while cases are manifests and handling between bays takes zero time. |
| Historical credibility | The [chronology study](research/chronology/README.md) caught participation before entry. All 120 current rosters built across 19 packs with no initial map warnings. | A plausible opening is one check. A credible account of the following hours needs evidence at later points. |
| Scale and detail | On seed 1 the field timetable reversed the incoming desk's decision about sending another load. Across twelve paired comparisons, transfer freed collecting crews every time and reduced total time to main clearing just once. | The twelve pairs reuse three workloads on two layouts and two clocks. The result is sensitive to the layout. |

I would keep the battalion milestone for **organization and field support**. It shows services interacting in one persistent world. It does not yet establish general battalion command in an ordinary historical engagement. In particular, an order chosen by the shift policy and delivered directly to a movement controller leaves the communication and interpretation of that order untested.

### Why historical coverage is narrower than the catalogue

The current [registry audit](../tools/panel_audit.py) and a fresh pack scan give the following counts. Readiness is an author label. A historical family can have several scenarios. The gallery and validation windows differ for 20 of the 47 catalogue entries with their own bands. That makes the time budget part of any comparison.

| Scope | Count |
|---|---:|
| Catalogue entries | 120 in 19 packs |
| Ready / work in progress | 65 / 55 |
| Ready entries in history or battle | 21 |
| Of those, entries with scenario-specific validation bands | 16 |
| Of those, entries with any held-out check | 7 |
| Held-out checks on those seven | 9 |
| Of those nine, checks in families with no recorded fitting | 0 |

The [saved four-seed panel](59-project-review.md#reading-the-evidence) yielded 36 matches, 77 misses and 13 undefined values among 126 held-out checks. Of those checks, 106 concern unfinished work. These are archived measurements at `71847c4`. Rechecking the register at the current revision establishes the scope of the evidence. It gives no new historical score.

A famous result can be unusual. I would judge the next historical study on one sequence of intermediate events, chosen before looking at the new runs. Specify the observation window, who was present, when a report could reach its recipient and what counts as an unanswered question. Use a separate source for evaluation where available. Keep missing observations visible. Compare the detailed simulation with a simple timetable before accepting the extra cost.

## A bounded next step

1. **Repair the three findings above.** Stop when the short observation gets no historical credit, single-run commands agree on identity, empty lists are handled, and the two bad histories fail the audit.
2. **Give the player one minute of responsibility.** Reuse the existing field desk at relief and [the live clerk's input pattern](../crates/sim/src/day.rs#L331-L395). Show only the received slips and open commitments. Let the player dispatch or wait, then reveal the observer record. Change an unseen delivery and check that the player's options and journal remain identical until news arrives. End after that decision and its consequences. A first-time player should be able to explain why the two arrangements called for different choices.
3. **Keep the common simulation general.** A transfer drill reached its named “Aid Post arrival” event at 31 seconds and ended at 35, yet its [generic result](../data/eras/1944/scenarios/drill-team-patient-transfer.toml#L59-L66) was `AttackerTookObjective`. Carry the named event, its time and the stop reason through common reports. Leave the interpretation to the scenario. Keep a person's interpretation of their situation in their beliefs when alternative interpretations can change a decision.

The second step is the smallest product test I would fund. It joins two existing strengths, the live clerk and the battalion ledger. It needs no new era, formation or campaign layer.

## How to check this review

Use a standalone release build or the [shared development loop](08-dev-loop.md). The following probes use the repository root and a temporary directory. The batch with an empty selection reproduces a failure on the reviewed revision.

```sh
rb=target/release/rb
out=$(mktemp -d)
RB_WIP=1 "$rb" check-pack --coverage $(dirname data/eras/*/pack.toml | sort) > "$out/packs.txt"
python3 -B tools/panel audit --rev HEAD --strict-families
python3 -B tools/panel audit docs/panel/heldout-71847c4.json --strict-families
"$rb" validate --only la-fiere --runs 2 --stats --limit 1
"$rb" validate --only la-fiere --runs 2 --stats
"$rb" replay --scenario all --limit 1 --no-legacy --out "$out/all.json"
"$rb" replay --scenario hedgerow --limit 1 --no-legacy --out "$out/one.json"
"$rb" battalion --field loan --seed 1 --timetable > "$out/loan.json"
"$rb" batch --scenario all --era 1863 --limit 1 --runs 1
```

To reproduce the two independent audit probes, keep the same shell and use copies in memory.

```sh
PYTHONPATH=docs/research/field python3 -B - "$out/loan.json" <<'PY'
import copy, json, sys
from study import summarize
with open(sys.argv[1]) as source:
    original = json.load(source)
baseline = summarize(original, "compact")
for change in ("prior promise", "duplicate"):
    record = copy.deepcopy(original)
    requests = record["loan"]["requests"]
    if change == "prior promise":
        slip = max((r for r in record["reports"] if r["company"] == 2 and
                    r["accepted"] and r["arrived"] < requests[0]["sent"]),
                   key=lambda r: r["at"])
        slip["promised"] = True
    else:
        requests.append(requests[0].copy())
    print(change, "accepted with unchanged summary",
          summarize(record, "compact") == baseline)
PY
```

At the reviewed revision, the release workspace passed 498 Rust tests with five benchmarks ignored. Nine Python suites passed 106 tests, including the field checks with saved inputs. All eight built-in pack checks passed. The separate scan included all 19 directories with work in progress enabled.

I reconstructed both compact result tables from all 26 saved ledgers and checked the saved repeat. Fresh runs of all 13 compact timetables and the seed 1 detailed transfer matched their saved JSON after removing only the build label. The two deliberately altered copies were tested separately. I inspected the interfaces and used the published studies for the wider comparisons. I did not rerun the entire historical panel, independently adjudicate historical sources or conduct a new player study.
