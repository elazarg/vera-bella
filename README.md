# Vera Bella

Vera Bella is a deterministic historical combat simulator with a browser replay viewer.
People have bodies, skills, equipment, and beliefs. Crews are made of those same people.
Orders travel through a chain of command and can arrive late, be misunderstood, or go unheard.

The long-term goal is an RTS in which you play one person in that chain, with the information
and authority of their billet. Today you can run AI-controlled engagements, inspect decisions
and reports, and compare many runs. You can also play one live role as a dispatch clerk.
Other roles still use AI controllers. See the [framework](docs/01-framework.md) and
[growth plan](docs/18-growth-plan.md).

**New gameplay is on hold for historical review.** Independent LLM reviewers judge
whether people behave sensibly across multiple seeds. Either side can lose.
The [first six reviews](docs/research/judgment/README.md) led to a
[closer look at three cases](docs/research/judgment/recheck/README.md).
Both reviewers found the prebriefed Brécourt episode credible. The
[direct measurements](docs/research/judgment/decisions/README.md) revealed people
walking kilometres in a few metres at Kommerscheidt and La Fière.
[Movement fixes and six reruns](docs/research/judgment/motion/README.md)
cleared the three original examples. [Tracking what people knew](docs/research/judgment/contact/README.md)
explains how a group could lose contact for almost an hour.
[A handover at La Fière](docs/research/judgment/succession/README.md) shows
why messages bypassed a wounded leader who had reported taking command.
Reviewers still question shorter repeated trips and long stops. Seven of
22 held-out cases have had a review.
The [battalion project review](docs/64-project-review.md) explains the earlier issues
with run identity, observation windows and service records.

## Watch from a laptop

The [original WebGL 2 viewer](render/index.html) draws the terrain, figures,
trees, vehicles and shadows on your computer. The separate review pages show
measurements and selected events. Use the viewer to watch the simulation.

**For a headless server**, run this from your laptop. Replace `my-server`
with your SSH host and `/path/to/vera-bella` with the remote checkout.

```sh
ssh -t -o ExitOnForwardFailure=yes -L 127.0.0.1:8000:127.0.0.1:8000 my-server \
  'cd /path/to/vera-bella && python3 -m http.server --bind 127.0.0.1 --directory render 8000'
```

Open [the viewer](http://127.0.0.1:8000/) while the connection is open.
Press **G** for the server's gallery or **Open** for a replay on your laptop.
Zoom in with the wheel to see 3D figures, drag to pan, use **Q** and **E**
to rotate and press **Space** to play or pause. The gear controls detail.
Press **Ctrl+C** in the terminal to stop serving. On a fresh clone, try the
[included exercises](http://127.0.0.1:8000/?gallery=examples/index.json)
until you generate a gallery.

**For offline viewing**, export the [gallery](render/gallery/README.md)
on the server and copy the resulting HTML file to your laptop. Open it
directly in a recent WebGL 2 browser. The file includes the viewer and
all selected runs. It can also open other replay files.

```sh
python3 tools/viewer-offline --all --out /tmp/vera-bella.html
```

## Explore all 120 scenarios

The [simulation review](docs/research/review/README.md) covers all 19 packs,
including unfinished cases and the separate support exercises. The
[follow-up](docs/research/review/recheck.md) explains why opening reports at
Rorke’s Drift fell from 1,078 to 98 and how a time limit can change the
apparent result of a scenario.

Run `python3 -B docs/research/review/review.py --out /tmp/vera-review` and open
`/tmp/vera-review/report.html` to explore the saved runs and historical checks.

## Follow the battalion watch

At minute 60 the new officer receives a book of old commitments. In one
exercise a truck leaves immediately. In another the officer waits, even
though the reported queue is longer. The [field replay and results](docs/research/field/README.md)
show why. Compare the desk's signed reports with actual stocks and follow
all 45 vehicles in a shared simulation of 460 staff and 56 attached people.

This reaches the battalion milestone for organization and field support.
The exercise uses synthetic demand and unarmed field parties. Its historical
checks cover two medical formations.

```sh
cargo build --locked --release -p rb-harness --bin rb
target/release/rb battalion --field direct --seed 1 --timetable > /tmp/direct.json
python3 -B docs/research/field/study.py --out /tmp/field
```

The timetable command gives one quick ledger. The study runs the full
comparison and builds `/tmp/field/report.html`. Start at **Relief** and
change **Direct service** to **Transfer station**.

## Follow the earlier medical shift

When the relief takes over at minute 60, a borrowed ambulance is still on
the road. Follow crew 90 back to its own company or replay the same shift
without the loan. At closing, one company has finished nine more cases and
another nine fewer. The total hides the change.

Build the offline replay from the repository root.

```sh
cargo build --locked --release -p rb-harness --bin rb
python3 -B docs/research/battalion/study.py --out /tmp/battalion
```

Open `/tmp/battalion/report.html`. The [exercise and results](docs/research/battalion/README.md)
cover 460 staff, four companies and 32 paired workloads. The [loan study](docs/research/battalion/loans.md)
explains why changing the ambulance assignments sometimes changes the supply
deliveries. This is a two-hour support exercise with synthetic demand.

[Drive the same ambulance](docs/research/battalion/movement.md) and compare
the two clocks on one map. The same eight cases travelled with the crew.
Their return to the lending company changed by 220 seconds.

```sh
python3 -B docs/research/battalion/movement.py --rb target/release/rb --out /tmp/ambulance
```

Open `/tmp/ambulance/report.html` and select **Relief**.

## Take over the shore watch

[At Malo-les-Bains](docs/research/shore/README.md), four boats share two shore
teams and one lifeboat. Does an incoming officer know enough to keep them
moving? Compare all 64 shifts in the offline replay. Select **First changed
call** to see why a 37-second delay changed nobody’s boarding time.

```sh
python3 -B docs/research/shore/report.py --rb target/release/rb --out /tmp/shore
```

Open `/tmp/shore/report.html` after building the engine as above.

## Check a battle against the record

At Bénouville, someone in the third glider received a message half a second
after the first landing. His own glider was still in the air. Follow person 64
in the [historical timeline study](docs/research/chronology/README.md) to see
how the corrected run differs. The study also covers Merville, Delville Wood
and Rorke's Drift.

Run `python3 -B docs/research/chronology/study.py --out /tmp/history-clocks`
and open `/tmp/history-clocks/report.html` to explore the saved runs offline.

## Take the desk in The Day Office

Two couriers, three destinations, eight hours. Pick a bag and send a courier.
More work comes in by pigeon. A bag can be signed for while you are still
waiting for the courier to return with the news.

With the Rust `wasm32-unknown-unknown` target installed, build the offline game
and open `/tmp/day.html` in a browser.

```sh
cargo build --locked --release -p rb-harness --example day_office --target wasm32-unknown-unknown
tools/day-office --out /tmp/day.html
```

Hand the desk to the AI, take it back or play the whole shift yourself.
At 16:00, compare what you heard with the signed receipts and replay your
choices. The [shift notes](docs/research/day/README.md) cover the controls,
the paired runs and what the movement model gets wrong about carrying a load.

## Try the training grounds

Run `python3 -m http.server -d render 8000` and open
[Field day](http://localhost:8000/?gallery=examples/grounds/index.json).
Press **Play from start**. Race four lengths, add a pack, pass a relay card
or coordinate runners, bearers and an air ambulance. Click a runner to see
their briefing, checkpoint time and paint tags.

Try **Relay** with **Paint on**, then switch **Practice** to **Emergency**.
Watch what happens between the signal board and the line. The buttons switch
between recorded runs of the same seed. Run `rb grounds --runs 16` for the
[paired comparisons and findings](docs/research/grounds/README.md).

## Watch the air ambulance

Two bearers carry a practice patient to a landing pad. Sometimes the helicopter waits
for them. Sometimes they wait for it. One of the three recorded requests is cancelled.

Run `python3 -m http.server -d render 8000` and open
[The air ambulance](http://localhost:8000/?gallery=examples/airlift/index.json).
Press **Play** from the approach or jump to **Load**. The arrows beside the seed
switch between runs. Both the airfield and the receiving hospital are off the map.

The [exercise notes](docs/63-air-ambulance.md) explain the clocks, outcomes and
assumptions. To take the three recordings and WebGL viewer offline, run

```sh
python3 tools/viewer-offline --manifest render/examples/airlift/index.json flight-1.json flight-2.json flight-7.json --out /tmp/air-ambulance.html
```

## Play The Pigeon Post

You are the dispatch clerk outside Paris in 1870–71. You have four mornings, 61 pigeons
and three bundles of mail. The loft confirms receipt. Did the postman reach the family
in time? After the shift, change one morning's decision and compare deliveries with
the same birds and weather.

With a built `rb`, generate the [standalone exercise](docs/research/post/README.md)
and open the file in a browser. It works offline.

```sh
target/release/rb pigeon-post --html > /tmp/pigeon-post.html
```

The [historical notes and results](docs/research/post/README.md#what-the-sources-support)
separate the postal record from the fictional shift. The
[project review](docs/59-project-review.md) explains how we assess historical outcomes
when a famous result might have been unlikely.

## Who heard the order?

Try the [guided relay](render/examples/index.json) in a fresh checkout with Python 3.

```sh
python3 -m http.server -d render 8000
```

Open [the guided replay](http://localhost:8000/?gallery=examples/index.json) in a WebGL 2
browser. At eight seconds, switch between **Leader**, **Recipient** and **Bystander**.
Two people heard the order. Which one adopted it, and when could the leader know?
Choose **Replies** to see the confirmations. The recording is an observer view, with
separate lines for what the speaker knows and what the observer can verify.

Press **G** for the [two-bearer exercise](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer).
Follow the practice patient through the lift and setdown. Why does the exercise continue
after both bearers let go? The [walkthrough](docs/59-project-review.md#one-transfer-two-ending-times)
links each time to a recorded event or an authored rule.

To take both examples offline, run the following command and open the resulting file in a browser.

```sh
python3 tools/viewer-offline --manifest render/examples/index.json relay2.json transfer.json --out /tmp/exercises.html
```

The [project review and work plan](docs/59-project-review.md) covers how the simulator works,
what the saved results support, and the boundaries between a scenario and a person's beliefs.
The [briefing study](docs/60-briefings.md) shows how changing one person's starting
information can change a decision even when the spoken words stay the same.
The [personal map exercises](docs/61-personal-maps.md) ask what someone can infer
about a room that changed before they arrived.
In [Two voices, how many witnesses?](docs/62-witnesses.md) a listener hears the same
description twice. Changing who saw it changes the reply.

## Run and watch a scenario

With Rust installed via rustup and Python 3 available, clone the repository and build the `rb` command.

```sh
cd vera-bella
cargo build --release
mkdir -p out
target/release/rb replay --scenario hedgerow --seed 1 --limit 120 --out "$PWD/out/hedgerow.json"
python3 -m http.server -d render 8000
```

On a shared checkout, use the queue to build and run the CLI.

```sh
tools/rbq run -- run --scenario hedgerow --seed 1 --limit 120 --log
tools/rbq run -- replay --scenario hedgerow --seed 1 --limit 120 --out "$PWD/out/hedgerow.json"
python3 -m http.server -d render 8000
```

Open [the local viewer](http://localhost:8000/) and drop `out/hedgerow.json` onto it. Press
`G` to browse the gallery if it has been generated. The
[gallery guide](render/gallery/README.md) covers generation and replay links.
The [live viewer guide](render/LIVE.md) covers running three experimental sectors
directly in a browser with WebAssembly and optional restart checkpoints.

For any queue example below, pass the arguments after `tools/rbq run --` directly to
`target/release/rb` on a standalone checkout.

To compare the listener's accounts offline, generate a page and open it in a browser.

```sh
tools/rbq run -- witnesses --html > /tmp/witnesses.html
```

## Era packs

| Pack | Coverage |
| --- | --- |
| **1944** | The original calibration set, from infantry and command drills to armour and field engineering. Examples include Lanzerath, Brécourt, Singling, Kommerscheidt, La Fière, and Omaha Dog White. [Sources and vignettes](docs/03-sources-and-vignettes.md) · [Platforms](docs/14-platforms.md) |
| **Classical** | Greek spearmen on open ground and around a rocky outcrop. [Greek ridge pair](docs/29-classical.md) |
| **1863** | Little Round Top and two mounted courier scenarios at Marsh Creek. [Infantry](docs/25-acw-1863.md) · [Scouts and couriers](docs/30-scouting-1863.md) |
| **1916** | A Western Front night raid, a wire-shelling drill and the D1 Mark I scenario at Flers with its infantry-only comparison. [Era notes](docs/06-eras.md) · [Mark I pair](docs/33-mark-i-1916.md) |
| **1943 Pacific** | Jungle patrols by day, at dusk and at night. [Patrol scenarios](docs/32-jungle-patrol.md) |
| **1991** | An armour encounter on desert ground in a sandstorm. [73 Easting scenario](docs/35-desert-1991.md) |
| **Napoleonic** | Maida, Hougoumont, Quatre Bras, and formation drills for infantry and cavalry. [Napoleonic model and results](docs/07-napoleonic.md) |
| **1973** | Valley of Tears: the 77th Battalion's ramps and Ben-Hanan's flank force against 60 Syrian tanks, 9 October 1973. Calibrated on outcome, tank losses, exchange ratio and engagement range. [Scenario notes](docs/24-golan-1973.md) |

The [built-in pack list](data/eras/packs.toml) controls which packs the CLI discovers automatically. Additional packs on disk can be loaded with `--pack DIR`.

Scenarios and validation bands live in [`data/eras/`](data/eras/). The CLI selects the pack
from the named scenario. Use `--era ID` for pack-wide commands and `RB_WIP=1` to include
work-in-progress scenarios in validation and gallery runs.

## Check a change

```sh
tools/rbq run -- check-pack
tools/rbq run -- batch --scenario hedgerow --runs 12
tools/rbq run -- validate --era 1944 --only lanzerath --runs 12
tools/rbq test
```

`check-pack` checks definitions and scenario construction. `validate` reports measurements,
observation windows and source-based hints. Use `tools/battle-review list` to find
held-out historical cases. `fingerprint` checks reproducibility, `xab` measures paired
differences between builds, and `lodcheck` compares mixed fidelity with full detail. The
[development loop](docs/08-dev-loop.md) covers snapshots of uncommitted files, reference
builds, profiling, caching, and file-scoped commits. The
[coverage guide](docs/12-coverage.md) explains how the project distinguishes a fitted
scenario from a held-out check.

## Code map

| Crate | Responsibility |
| --- | --- |
| [`core`](crates/core/) | World records, model interfaces, and the observation and action contract |
| [`data`](crates/data/) | Era packs, scenario definitions, and validation band loading |
| [`senses`](crates/senses/), [`effects`](crates/effects/), [`comms`](crates/comms/) | Perception and belief, physical effects, and message delivery |
| [`doctrine`](crates/doctrine/) | AI controllers and doctrine parameters |
| [`sim`](crates/sim/) | Simulation tick, scenario construction, and fidelity policy |
| [`harness`](crates/harness/) | The `rb` CLI, experiments, diagnostics, and replay export |

See [architecture decisions](docs/09-architecture.md) for the design boundaries,
[performance notes](docs/05-performance.md) for the measured trade-offs, and the
[replay schema](render/SCHEMA.md) for the browser interface.
