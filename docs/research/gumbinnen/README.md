# Gumbinnen, 20 August 1914

[Private replay](https://real-bellum-gumbinnen.eloquentfolio8.chatgpt.site) · [Results](results.json) · [Individual protocol](individual-protocol.md) · [Joint timing and memory control](timing.md)

**Do people begin pauses together when they can see and hear one another?** In this model the answer depends on the information available. With neighbour observation alone, counting starts in a five-minute interval gives the opposite conclusion depending on when people can observe earlier changes. Counting only decisions in the same minute produces a different answer again. [See the clock comparison](#do-the-results-depend-on-a-shared-clock).

The ordinary simulator already has [individual message reception](../../../crates/comms/src/lib.rs) and [responses to observed peers](../../../crates/senses/src/integrate.rs). This separate [scale experiment](../../../crates/sim/src/formation_day.rs) tests a much simpler mechanism. Its conclusions apply to that mechanism alone.

## Original same-instant replay

At 11:00 with **Same instant** selected, eight people received a report that a speaker in another group had paused. Persons 04 and 08 began pauses. Persons 06 and 10 were already paused. The other four recipients continued participating. Switch conditions to see the same people and clock under different information histories. Each variant runs from the start of the day. A difference at 11:00 can reflect earlier feedback as well as that interval's information.

Everyone acts on the previous snapshot using a separate draw. Ten-person groups are rings. A rotating speaker sends a report to the next group in the same company. It takes one step to arrive. After another step, a listener who received it can observe that their preceding neighbour acknowledged it. This gives limited knowledge of another person's information. It assumes honest, visible acknowledgements and does not represent full common knowledge, agreement with a statement, or intent to coordinate. The private-memory condition preserves the marginal chance of using that older report while removing its dependence on the neighbour's receipt.

The environment sets shared sector opening times and an interruption probability based on prior participation. These conditions are imposed. Responses, local counts and timing emerge from individual updates. No battalion has a pause state. The [original design](protocol.md) at `f005582` imposed synchronization through common draws and thresholds. Its [archived results](forced_results.json) illustrate the behaviour of those rules and are excluded from the comparison below.

## Original findings with simultaneous decisions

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

## Do the results depend on a shared clock?

[Protocol and post hoc check](clocks.md) · [Clock results](clock-results.json) · [Independent sample replay](verify_sample.py) · [Civilian comparison](../behaviour/README.md#trial-02--do-nearby-people-add-information)

The viewer now opens in **Staggered** mode. Select **Same instant** to reproduce the original table and description above. Each person has a fixed decision minute within each five-minute window. Seeing a neighbour who acted earlier can change the probability of starting or ending a pause. People deciding in the same minute see each other's earlier states. The five-minute windows for sector conditions and reports stay fixed. The clock slots are synthetic. They introduce an ordering without requiring another full pass through the population every minute.

In the opening replay at 11:00, person 08 paused at 10:57. Person 07 could see that change at 10:58 and paused. Person 06 saw a change at 11:00 and remained paused. To check whether earlier updates mattered, hold the starting snapshot, report history and each individual's draw fixed. Freezing local observations for that interval alone changes 07's decision and leaves 06's unchanged. In contrast, switching the clock in the viewer changes all previous intervals too. The independent Python calculation reconstructs the 82,800 displayed decisions across 60 replays from their prior snapshots, recorded report contents, seed and the published weights. It checks delivery, retention, observation order and agreement with the Rust results. It cannot verify what any real individual knew.

The five-minute neighbour result changed direction. The paired change was +20.47 per 10,000 eligible local pairs (range +20.22 to +20.64), positive on all 16 seeds. The alternative allocation gave +20.41. Acknowledgement added +0.44 over private memory under staggering, versus +0.48 on the original clock. A five-minute coincidence can include a response to an earlier change. Person-level timing matters more for this result than the extra acknowledgement rule.

### Counting starts in the same minute

This follow-up was specified **after** observing the five-minute reversal. The same-minute comparison is restricted to pairs who both started the interval participating and were scheduled to decide in the same minute. The random pairs are also drawn from the same battalion and decision minute. No one can see a simultaneous change. Each excess count below is per 10,000 pairs eligible for that column, averaged over 16 seeds at 800 people with all 191 units assigned.

| Available information | Frozen, five minutes | Staggered, five minutes | Staggered, one minute |
| --- | ---: | ---: | ---: |
| Private | +0.02 | +0.02 | −0.02 |
| Neighbours | −9.92 | +10.55 | −9.68 |
| Reports | +1.66 | +27.22 | +4.37 |
| Private memory | +9.46 | +36.72 | +12.99 |
| Acknowledgement | +9.94 | +37.16 | +13.56 |

Neighbours alone give excess starts across five minutes but fewer than expected among people deciding in the same minute. The latter held for all 16 seeds, ranging from −10.42 to −9.19. The sign reversal is a warning about the measurement window. The columns have different eligibility criteria. Their difference cannot count individual acts of imitation. Reports are still delivered on shared boundaries and the same speaker reaches several listeners. Positive residuals under reports could reflect correlated information.

The separate [held-cohort check](../behaviour/local_onset.json) does not establish the assumed neighbour coefficient. The trial has no basis for assigning these timing parameters to the historical population. Keep the clocks as alternative hypotheses and record which one was used.

### Verification and cost

At revision `39b8efb`, queue job 6141 took 96 s wall and 90 s CPU on one core for the 160 main runs including minute statistics, with a reported peak of 15 MB. Jobs 6142 and 6143 took 5 and 7 s for the two ten-run size checks. The 180 staggered runs preserved every earlier field from the initial staggered pass at `389bab2`. Delivery counts and private-only results matched the original clock. Repeat passes are checks of the same seeds.

## Historical scope and computational cost

The [German Historical Museum](https://www.dhm.de/lemo/kapitel/erster-weltkrieg/kriegsverlauf/gumbinnen-1914) describes the encounter in East Prussia. [Gumbinner Heimatbrief 124, p. 53](https://kreis-gumbinnen.de/wp-content/uploads/heimatbriefe/Gumbinner%20Heimatbrief%20124.pdf#page=55) and [Strokov, note 763](https://militera.lib.ru/science/strokov_aa/app.html) give 105 German and 86 Russian infantry battalions. Both reference the same German history. The [initial protocol](protocol.md) records exclusions. No per-battalion strength return was verified. The [configuration](../../../data/formation/gumbinnen-1914.toml) specifies synthetic sector allocations, organization, clocks and response weights. The known historical outcome played no role in the scoring. This is an exposed case for scale research. It cannot validate historical behaviour, casualties, movement or victory.

At `0250948`, queue job 6129 ran the 160 main simulations on one core in 67 s wall, 63 s CPU, with 15 MB reported peak memory. Jobs 6130 and 6131 took 3 and 5 s wall for ten simulations each at 600 and 1,000 people per battalion. Those sizes are workload checks with one seed each. The resulting 114,600 to 191,000 individual participation states have no positions or paths. The ordinary engine's separate 3,321-person movement benchmark does not establish this capacity for full simulations.

## Reproduction

From the repository root, use a fresh output directory because the harness protects existing results.

```sh
export RBQ_REMOTE=none
mkdir -p out
dest=$(mktemp -d "$PWD/out/gumbinnen-repro.XXXXXX")
mkdir "$dest/live"
tools/rbq test --rev 39b8efb -- -p rb-sim -p rb-harness --lib
for n in 800 600 1000; do
  runs=1
  if [ "$n" = 800 ]; then runs=16; fi
  tools/rbq run --rev 0250948 --cpus 1 --exclusive -- formation-day --size "$n" --runs "$runs" --out "$dest/$n.json"
  tools/rbq run --rev 39b8efb --cpus 1 --exclusive -- formation-day --staggered --size "$n" --runs "$runs" --out "$dest/live/$n.json"
done
python3 -B docs/research/gumbinnen/report.py "$dest" > "$dest/results.json"
python3 -B docs/research/gumbinnen/report.py "$dest" --staggered "$dest/live" --html "$dest/replay.html" > "$dest/clock-results.json"
cmp "$dest/clock-results.json" docs/research/gumbinnen/clock-results.json
cmp "$dest/results.json" docs/research/gumbinnen/results.json
```

To check the earlier four conditions, repeat only the same-instant command for each size in a second empty directory at `dba7019` and pass that directory to the report via `--compare`. The recorded comparison matched every earlier field for all 144 common runs, including every saved frame and individual trace. The report checks roster bounds, timing, channel availability, receipt continuity and accounting. The viewer retains seed 1, selected in advance, for each of the 60 combinations. To check the earlier staggered runs pass their directory with `--previous` alongside `--staggered`.
