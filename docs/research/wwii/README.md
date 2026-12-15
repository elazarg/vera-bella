# WWII field studies | From one passenger to a whole group

[Reproduce the replay](#reproduce) · [First protocol](protocol.md) · [Paired results](results.json) · [Additional seed protocol](dependence-protocol.md) · [Prediction scores](dependence.json)

Three featured replays from 256 simulated six-hour shifts and 14 ground runs. In Dunkirk, pause at **End** and change boarding while keeping individual readiness. In the ground tabs, **First change** and **Peak** skip to recorded events. Each chapter retains the entire first run. No seed was chosen by its result.

## 1940 | From the beach at Malo-les-Bains

The [wartime RNLI account](https://lifeboatmagazinearchive.rnli.org/volume/war-years/1940/the-life-boats-of-ramsgate-and-margate-at-dunkirk) describes the Ramsgate lifeboat Prudential at Malo-les-Bains overnight 30–31 May. It describes an early change in the number of small boats, then four ferrying passengers, a single boarding point, eight passengers in a full wherry and up to 160 on the lifeboat in calm conditions. The [RNLI retrospective](https://rnli.org/about-us/our-history/timeline/1940-dunkirk-little-ships) also describes changing conditions and operations beyond the first night. These accounts share an institution and potentially underlying records. Count them as one source family.

The first-night estimate of roughly 800 was known before simulation. This experiment covers only the four-boat arrangement with a synthetic starting queue of 1,000. The six-hour duration, delays and repeated use of the calm-water ceiling are assumptions. Times and ranges are in the [input](../../../data/support/malo-1940.toml). The comparison cannot estimate actual evacuations, model the entire operation or predict survival. No delay was taken from the modern civilian experiment.

The new [simulation](../../../crates/sim/src/embark.rs) and [command](../../../crates/harness/src/cmd/embark.rs) advance between events independently of the ground engine. Every departure assigns a batch of eight from the waiting population. The boat reaches shore, boards people serially, travels back and waits its turn at a single shared handoff. When the lifeboat fills it goes offshore. Delivery is credited halfway through the round trip. The model counts passengers leaving the beach when each boarding finishes, and arriving at the lifeboat when a batch handoff finishes. A work boat can return for another load while the lifeboat is away. Distances, boat paths and waiting positions in the viewer are schematic.

Two different changes can produce superficially similar collective behaviour. First, one delay draw per passenger versus one shared by all eight changes dependence while keeping the same individual delay distribution. Second, the release rule can require all eight to be ready before serial boarding starts. Random streams follow boat and trip number. Serial service durations and crossing draws match across conditions at those indices. Shore time includes the full six hours for everyone still ashore at cutoff. Alongside time sums boat-minutes before handoff starts.

| Readiness | Release | Left beach, mean | Delivered, mean | Shore min per person | Waiting boat-min | Runs delivering 800 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Individual | In order | 808.4 | 662.5 | 213.69 | 153.6 | 9/64 |
| Individual | Wait for all | 786.8 | 645.0 | 217.62 | 142.7 | 2/64 |
| Shared | In order | 834.3 | 777.5 | 207.18 | 190.0 | 55/64 |
| Shared | Wait for all | 834.3 | 777.5 | 207.18 | 190.0 | 55/64 |

Waiting for the full group increased time ashore in every individual-readiness pair, by 0.57 to 5.29 minutes per initial person. It reduced completed deliveries in seven pairs by 160 each. In the other 57, the ship count hid the delay. Both shared-readiness conditions agree exactly by construction. This is a useful model check. Seed 1 is one of the seven cases with a whole transfer difference. Its apparent match to the historical account in the first condition is weak evidence. Only nine of 64 draws in that condition give 800.

The [shore watch comparison](../shore/README.md) reuses the original transfers
and tests how shared shore teams, delayed reports and a relief officer change
passenger times. The original sweep reproduces byte for byte.

## 1943 and 1944 | What does the group count hide?

The [Pacific patrol](../../32-jungle-patrol.md) is an authored composite. [Northern Solomons](https://history.army.mil/portals/143/Images/Publications/catalog/72-10.pdf) provides historical context. [Lanzerath](../../../data/eras/1944/scenarios/lanzerath-real.toml) uses the project's prior real-ground scenario. A [US Army historical visit](https://www.army.mil/article/257881/12_cab_soldiers_visit_world_war_ii_sites_in_belgium_and_luxembourg) describes the small reconnaissance platoon. Its historical headcount and the simulated side roster cover different scopes. The simulation represents a short window. Neither episode was tuned for this comparison.

An interruption means any active person with a nonsteady nerve code at an integer-second sample. This broad indicator combines different internal states. It cannot establish fear, willingness or a pause in physical movement. Return is the first subsequent steady sample before leaving play. Later interruptions count in the time series. A person who leaves before a first return enters a separate category. The completed median excludes such cases. The two tabs count people across both sides.

| First run | Roster | Ever interrupted | Peak simultaneous | Returned | Out before return | Median completed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pacific, 15 minutes | 22 | 7 | 4 | 6 | 1 | 4.5 s |
| Lanzerath, 30 minutes | 162 | 129 | 42 | 129 | 0 | 5 s |

In the earlier [behaviour study](../behaviour/README.md), matching context changed the apparent benefit of preserving joint timing. Here we ask a narrower question about the game itself. At each elapsed second, give every person exactly the same probability of interruption under either forecast, using the four reference seeds for that person's estimate. Preserve the entire roster draw in one forecast and draw independently in the other. Both have the same expected count by construction. The [analysis](dependence.py) uses exact convolution, checks that equality at every step and scores the full distribution on seeds 5–7.

| Scenario | Common seconds | Individual draw error | Joint draw error | Joint improved |
| --- | ---: | ---: | ---: | ---: |
| Pacific | 638 | 0.001266 | 0.001199 | 3/3 |
| Lanzerath | 1,800 | 0.044673 | 0.045059 | 0/3 |

Lower is better within each row. Average change with joint draws was about 5.2% lower error for the Pacific and 0.9% higher for Lanzerath. Shorter Pacific runs truncate its test and the long quiet approach dominates the window. The sample is small. Shared circumstances, roster differences, conditional timing and sampling variability all remain possible explanations. This does not identify peer influence, justify a theatre-specific multiplier or validate historical behaviour. New seeds are repeats of the same scenarios.

## Reproduce

Run from the repository root with an unused absolute output directory. The [report builder](report.py) reuses the existing communication audit. The queue reused the game build 568dbf66ca8f for 5b9bef1 because the intervening changes were research files. The frozen ground commands run unchanged and separately from the new support command.

```sh
export RBQ_REMOTE=none RB_WIP=1
D="$(mktemp -d)"
mkdir -p "$D/check"
tools/rbq run --cpus 1 --rev 84940d5 -- embark --out "$D/embark.json"
for seed in 1 2 3 4 5 6 7; do
  for entry in jungle-patrol-day:900 lanzerath-real:1800; do
    name=${entry%:*}
    dest="$D/check/$name-$seed.json"
    if [ "$seed" = 1 ]; then dest="$D/$name.json"; fi
    tools/rbq run --cpus 1 --rev 5b9bef1 -- replay --scenario "$name" --seed "$seed" --limit "${entry#*:}" --hz 2 --out "$dest"
  done
done
R=docs/research/wwii
python3 -B "$R/dependence.py" "$D" | cmp - "$R/dependence.json"
python3 -B "$R/report.py" "$D" --html "$D/replay.html" | cmp - "$R/results.json"
python3 -B "$R/test_report.py"
tools/rbq test --rev 84940d5 -- -p rb-sim -p rb-harness --lib
```

On this shared host, the saved local directory is `out/wwii`. The offline replay needs no web server. The seed 1 files and all additional traces are identified by SHA-256 in the results. Jobs 6096–6097 and 6102–6113 ran one core each, up to three concurrently. Job 6100 ran the support sweep on one core. The queued library tests used the five-core shared budget.
