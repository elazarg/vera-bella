# Gumbinnen, 20 August 1914

[Private replay](https://real-bellum-gumbinnen.eloquentfolio8.chatgpt.site) · [Results](results.json) · [Individual protocol](individual-protocol.md) · [Joint timing and memory control](timing.md)

**Do people begin pauses together when they can see and hear one another?** In this model the answer depends on the information available. Observing two neighbours increased agreement about state while reducing simultaneous starts relative to random pairing. A group that looks synchronized in a snapshot can have staggered transitions.

The ordinary simulator already has [individual message reception](../../../crates/comms/src/lib.rs) and [responses to observed peers](../../../crates/senses/src/integrate.rs). This separate [scale experiment](../../../crates/sim/src/formation_day.rs) tests a much simpler mechanism. Its conclusions apply to that mechanism alone.

## What the replay shows

At 11:00 in the default replay, eight people received a report that a speaker in another group had paused. Persons 04 and 08 began pauses. Persons 06 and 10 were already paused. The other four recipients continued participating. Switch conditions to see the same people and clock under different information histories. Each variant runs from the start of the day. A difference at 11:00 can reflect earlier feedback as well as that interval's information.

Everyone acts on the previous snapshot using a separate draw. Ten-person groups are rings. A rotating speaker sends a report to the next group in the same company. It takes one step to arrive. After another step, a listener who received it can observe that their preceding neighbour acknowledged it. This gives limited knowledge of another person's information. It assumes honest, visible acknowledgements and does not represent full common knowledge, agreement with a statement, or intent to coordinate. The private-memory condition preserves the marginal chance of using that older report while removing its dependence on the neighbour's receipt.

The environment sets shared sector opening times and an interruption probability based on prior participation. These conditions are imposed. Responses, local counts and timing emerge from individual updates. No battalion has a pause state. The [original design](protocol.md) at `f005582` imposed synchronization through common draws and thresholds. Its [archived results](forced_results.json) illustrate the behaviour of those rules and are excluded from the comparison below.

## Findings

Means across 16 paired seeds at 800 assumed people per battalion, with all 191 assigned. Each run covers 15,864,000 individual five-minute intervals in open sectors.

| Information | Time paused | Excess state agreement (percentage points) | Excess joint starts per 10,000 eligible pairs |
| --- | ---: | ---: | ---: |
| Private | 25.61% | +0.001 | +0.02 |
| Observe neighbours | 25.37% | +2.111 | −9.92 |
| Also receive reports | 25.16% | +2.339 | +1.66 |
| Reports and private memory | 24.93% | +3.044 | +9.46 |
| Reports and acknowledgement | 24.93% | +3.079 | +9.94 |

For agreement, compare pairs in a ten-person group with distinct random pairs from their battalion at the same time. Average over open battalion intervals. For joint starts, consider only pairs where both people were participating before the interval. For A eligible people and S new pauses in a battalion, the expected fraction is S(S−1) / [A(A−1)]. Weight that fraction by the number of eligible local pairs. Pool observed minus expected counts across intervals and divide by the eligible pair count. No order can be inferred within five minutes. The JSON stores both excess measures in percentage points. Multiply joint_pp by 100 for the table.

Acknowledgement added 0.48 joint starts per 10,000 over private memory, with a paired range of 0.34–0.69. With 22 German battalions unassigned it added 0.50. All 16 differences were positive in both allocations. The difference is small relative to the effect of retaining an old report. The comparison changes how retention is correlated across people. It cannot identify historical beliefs or isolate a psychological cause. Seed variation describes simulation noise only.

## Historical scope and computational cost

The [German Historical Museum](https://www.dhm.de/lemo/kapitel/erster-weltkrieg/kriegsverlauf/gumbinnen-1914) describes the encounter in East Prussia. [Gumbinner Heimatbrief 124, p. 53](https://kreis-gumbinnen.de/wp-content/uploads/heimatbriefe/Gumbinner%20Heimatbrief%20124.pdf#page=55) and [Strokov, note 763](https://militera.lib.ru/science/strokov_aa/app.html) give 105 German and 86 Russian infantry battalions. Both reference the same German history. The [initial protocol](protocol.md) records exclusions. No per-battalion strength return was verified. The [configuration](../../../data/formation/gumbinnen-1914.toml) specifies synthetic sector allocations, organization, clocks and response weights. The known historical outcome played no role in the scoring. This is an exposed case for scale research. It cannot validate historical behaviour, casualties, movement or victory.

At `0250948`, queue job 6129 ran the 160 main simulations on one core in 67 s wall, 63 s CPU, with 15 MB reported peak memory. Jobs 6130 and 6131 took 3 and 5 s wall for ten simulations each at 600 and 1,000 people per battalion. Those sizes are workload checks with one seed each. The resulting 114,600 to 191,000 individual participation states have no positions or paths. The ordinary engine's separate 3,321-person movement benchmark does not establish this capacity for full simulations.

## Reproduction

From the repository root, use a fresh output directory because the harness protects existing results.

```sh
export RBQ_REMOTE=none
dest=$(mktemp -d "$PWD/out/gumbinnen-repro.XXXXXX")
tools/rbq test --rev 0250948 -- -p rb-sim -p rb-harness --lib
for n in 800 600 1000; do
  runs=1
  if [ "$n" = 800 ]; then runs=16; fi
  tools/rbq run --rev 0250948 --cpus 1 --exclusive -- formation-day --size "$n" --runs "$runs" --out "$dest/$n.json"
done
python3 -B docs/research/gumbinnen/report.py "$dest" --html "$dest/replay.html" > "$dest/results.json"
cmp "$dest/results.json" docs/research/gumbinnen/results.json
```

To check the earlier four conditions, repeat the run loop in a second empty directory at `dba7019` and pass that directory to the report via `--compare`. The recorded comparison matched every earlier field for all 144 common runs, including every saved frame and individual trace. The report checks roster bounds, timing, channel availability, receipt continuity and accounting. The viewer retains seed 1, selected in advance, for each of the 30 combinations.
