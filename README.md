# Vera Bella

Vera Bella is a deterministic historical combat simulator. You can run battles in your browser or on the command line.
People have bodies, skills, equipment, and beliefs. Crews are made of those same people.
Orders travel through a chain of command and can arrive late, be misunderstood, or go unheard.

The long-term goal is an RTS in which you play one person in that chain, with the information
and authority of their billet. Today you can run AI-controlled engagements, inspect decisions
and reports, and compare many runs. You can play a dispatch clerk in the Day Office
or choose which post receives the first delivery during a battalion action. See the [framework](docs/01-framework.md) and
[growth plan](docs/18-growth-plan.md).

[Real-time design and role roadmap](docs/69-real-time-design.md) covers the cost of
knowledge and movement, the browser benchmarks and the path from dispatch to air operations.
[Explore the timing results](http://127.0.0.1:8765/design.html) while `tools/watch` is running,
or open [the standalone page](docs/real-time.html) from disk.

[Start a live simulation](#start-a-live-simulation) ·
[Field guide](#open-the-field-guide) · [Historical review](#historical-review) ·
[Play the Day Office](#take-the-desk-in-the-day-office) · [Run a scenario](#run-and-watch-a-scenario) ·
[Check a change](#check-a-change) · [Code map](#code-map)

## Start a live simulation

[Start Brécourt](http://127.0.0.1:8765/) · [Browse all scenarios](http://127.0.0.1:8765/?library=all) ·
[Battle atlas](http://127.0.0.1:8765/?library=history) · [New battles](http://127.0.0.1:8765/?library=first) ·
[Battalion duty](http://127.0.0.1:8765/?library=command) ·
[Repeat seed 42](http://127.0.0.1:8765/?scene=brecourt&seed=42) ·
[Watch El Firdan](http://127.0.0.1:8765/?scene=el-firdan&seed=1)

[Compare infantry gaits](http://127.0.0.1:8765/?scene=drill-march-us&seed=1&play=0&camera=aerial&stride=1) · [Motion study and measurements](docs/stride.md)

These links use a server on your machine. From the repository root, install
the WebAssembly target once and run `tools/watch`. The build uses the
repository's Rust toolchain, Python 3.11+ and Node 20.19+.

```sh
rustup target add wasm32-unknown-unknown
tools/watch
```

The browser runs the Rust simulation locally. The first link starts a fresh
run from above at normal speed. **G** opens the catalogue, including scenarios
marked **Work in progress**. **New run** changes the random seed. To repeat a
run, use **Details → Restart seed**, enter a seed in the scenario's details,
or reopen the URL from the address bar. The **Copy view link** button
(chain icon) remembers the selected time, camera and observer. The link
runs that seed again and opens paused. It needs the same local server,
engine, scenario data and options. Large engagements can take longer to start
or seek. The units act under AI control. You can inspect their decisions.

[Take the watch at Crossroads](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&t=64.9&play=0).
In this fictional 177-person engagement, choose **Escort load** or **Stay
with squad** for the reserve scout, then choose a post to supply. Use Back
to try the other assignment on the same seed. Click the gold delivery status to
find whoever has the load. [How the relay works](docs/battalion-engagement.md).

In [Battalion watch](http://127.0.0.1:8765/?scene=drill-battalion-watch&seed=1&t=84.9&play=0)
you can choose which company receives the first load of ammunition. Follow
a runner or the medic in **Battalion duty → People**. The [smaller exercise](http://127.0.0.1:8765/?scene=drill-battalion-relief&seed=1&play=0)
has 13 people. **Take the watch** jumps to the decision. [How the duty book works](docs/battalion-roles.md).

Drag to pan. Right-drag or Shift-drag to change the viewing direction.
Use **J** for the tactical map, **M** for markers and **U** to hide or
restore the interface. Scroll or pinch toward someone to descend smoothly
into third person. Zoom back out to rise above the action. The aerial camera
stops closer to the ground on small maps and phones. Use **J** for a full overview.
Select a person or vehicle and press **F** to follow. **Space** pauses or resumes.

Press **P** for third person. Drag to orbit, then press **P** again to
restore the previous view. **B** shows what the selected person believes.
Try [the first tank commander at El Firdan](http://127.0.0.1:8765/?scene=el-firdan&seed=1&veh=32&camera=aerial&belief=1&t=30&play=0).
Choose **Gunner** to compare observations at the same instant. **Fit**
frames the observer and the estimated positions. Press **B** again to see
the full battlefield. [How to read the marks](render/LIVE.md#reading-belief).

Compare [standard hearing](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=197&play=0)
with [habituation](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=197&play=0&hearing=adaptive).
Both start paused at 3:17 in Rifleman 39's Belief view. Look for **Familiar
gunfire**. The [experiment](docs/37-senses.md#12-repeated-gunfire-and-attention)
affects what the soldier pays attention to. Switch models in **Belief** or
**Details** to compare the same moment, or choose one in **Scenarios** before starting.

[Compare Gunner 47's view at 2:24](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=47&belief=1&camera=aerial&t=144&play=0&attention=shared).
He looks south and sees four unidentified figures. Switch off
**Shared attention** to rerun the same seed. The count falls to two.
Neither picture tells him which side the figures belong to.

[Watch a platoon leader at Lanzerath](http://127.0.0.1:8765/?scene=lanzerath&seed=7&sel=0&belief=1&camera=aerial&t=40.2&play=0&attention=shared).
At 0:40.2 he's taking in a contact report. He hears distant fire without
locating it and retains a separate warning about incoming fire. Both experiments are
optional and can [run together](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=199&play=0&hearing=adaptive&attention=shared).

The build also writes `out/watch/index.html`. Open it directly in a
WebGL 2 browser to play offline. Use `tools/watch --build-only` to update
that file without starting a server. The simulator needs no recordings.
For historical examples and comparisons, [open the field guide](#open-the-field-guide).

## Open the field guide

Follow one rifleman through a hedgerow at Brécourt in two recordings.
Move the clock, then choose **Inspect both paths** to open the 3D viewer at
that instant. The [field guide](docs/research/guide/README.md) also includes
the replay library and three studies of decisions under fire.

Run this from the repository root with Python 3.11 or newer. Open
`out/guide/index.html` in a browser. The guide works offline. The map and
charts work without WebGL. Use a WebGL 2 browser for the replays.

```sh
python3 -B docs/research/guide/build.py --out out/guide
```

To copy the guide to another computer, add `--zip out/vera-bella-review.zip`
to the command. Extract it and open `Vera Bella/index.html`.

[![Two paths through the Brécourt hedgerow in the replay viewer. The inspector compares the distance, displacement and timing of Rifleman 8 across two seeds.](docs/research/guide/preview.png)](docs/research/guide/README.md)

## Watch your first replay

Run this from the repository root. The [starter library](render/examples/starter.json)
is included, so you can start with Python 3 and a WebGL 2 browser before building Rust.

```sh
python3 -m http.server --bind 127.0.0.1 --directory render 8000
```

Open the [battle atlas](http://127.0.0.1:8000/) and choose **Brécourt Manor**.
Choose **Rifleman’s path** as the starting moment and **Play seed 1**.
The replay pauses at four minutes. Choose **Seed 2** under **Compare paths**,
then **Fit both**. [Open that comparison directly](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=brecourt&seed=1&t=240&sel=8&tab=path&trail=300&compare=2&play=0).
Rifleman 8 travels about 161 metres in the first recording and 115 in the second.
His straight-line displacement is shorter in both. The inspector measures the
recorded samples, so it can miss movement between them.

For a different question, [inspect a tank at the instant of its knockout](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=3&chapter=0&play=0).
The crew of 2e Cie 1 can no longer operate the tank. Under **Knockout**,
check the two seats and the number of perforations. Advance to **Driver
leaves**. The **Crew** section reflects the new time while **Knockout**
preserves the record at 21:02.1.

[Return to Brécourt at 2:25](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=brecourt&seed=1&t=145&sel=16&tab=state&follow=16&play=0).
Squad Leader 16 has just been taken prisoner. Select **#10** to see who
took him. Close the inspector and select **2 prisoners** in the German
totals. The other man, #17, surrendered at 1:44.

Use **Space** to play, drag to pan, and scroll or pinch to zoom.
**R** searches the roster by name, unit, number or state. **G** returns to the library.
**?** shows controls. Press **Ctrl+C** in the terminal to stop the server.

## Historical review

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
In [eight paired runs](docs/research/judgment/positions/README.md), a squad
leader repeatedly sought cover inside a closed building. An experimental
rule removed those requests. Short trips persisted, so it remains off.

The [Quatre Bras study](docs/research/judgment/quatre-bras/README.md)
follows six full runs of the 42nd Highlanders and the 69th Foot. In one
run 86 men surrendered at two corners of the map. The two packets await
independent review. To give a fresh opinion, [prepare a reading copy](docs/research/judgment/README.md#prepare-a-reading-copy)
before opening the study.

Seven cases have had a review. The current inventory lists 24 held-out historical cases,
including 17 still marked work in progress. Run `tools/battle-review list`
for the observation windows. With Git history available, run
`tools/battle-review coverage` to verify each round at its own revision and
see which cases still need a review. Add `--json` for the individual records.

To explore the evidence in a browser, run the following with Git history available.

```sh
tools/battle-review coverage --html out/reviews.html
```

Open `out/reviews.html`. Choose **Lanzerath ridge**, select **2./FJR 9**
and keep **50 m from start**. Under **Compare one person**, choose
**Last 5 min** and switch seeds. In the original packet, zero, 27 and 25
people first reached that distance during the final five minutes. Choose a
roster number to inspect the same person across the three runs. For a new
review, [export a reading copy without previous opinions](docs/research/judgment/README.md#prepare-a-reading-copy).

In [28 full Montcornet runs](docs/research/montcornet/README.md), the tanks
usually reached both bridges. Mean losses stayed below the historical estimate.
Of 53 losses, two occurred without a perforating hit. Both recordings are
in the starter library.

Explore the measurements offline with Python 3.11 or later. These commands
use saved observations. Open `out/montcornet.html` for the tank losses and
`out/la-fiere/index.html` for the two movement traces on a shared clock.
Open `out/quatre-bras/index.html` to inspect the approach of the cavalry.

```sh
python3 -B tools/panel evidence docs/research/montcornet/seeds-*.txt --out out/montcornet.html
python3 -B docs/research/judgment/positions/study.py --out out/la-fiere
python3 -B docs/research/judgment/quatre-bras/study.py --out out/quatre-bras
```

The [project review](docs/68-project-review.md) covers the findings, what
changed in the simulator and how to repeat the checks.
The [battalion project review](docs/64-project-review.md) explains the earlier issues
with run identity, observation windows and service records.

## Watch from a laptop

**For a headless server**, run this from your laptop. Replace `my-server`
with your SSH host and `/path/to/vera-bella` with the remote checkout.

```sh
ssh -t -o ExitOnForwardFailure=yes -L 127.0.0.1:8000:127.0.0.1:8000 my-server \
  'cd /path/to/vera-bella && python3 -m http.server --bind 127.0.0.1 --directory render 8000'
```

Open [the viewer](http://127.0.0.1:8000/) while the connection is open.
The [WebGL viewer](render/index.html) runs on your laptop. Press **G** for
the server's gallery or **Open file** for a local recording. If a generated
gallery or standalone `render/replay.json` is already present, the
[starter library](http://127.0.0.1:8000/?gallery=examples/starter.json)
remains available.

**For offline viewing**, export the [gallery](render/gallery/README.md)
on the server and copy the resulting HTML file to your laptop. Open it
directly in a recent WebGL 2 browser. The file includes the viewer and
all selected runs. It can also open other replay files.

```sh
python3 -B tools/viewer-offline --all --out /tmp/vera-bella.html
# To export the starter library even if a local gallery is present
python3 -B tools/viewer-offline --manifest render/examples/starter.json --all --out out/vera-bella.html
```

## Explore the scenarios

The 21 packs contain 276 scenarios. The browser groups these into 259
entries. Choose a setup for **Lanzerath**, **El Firdan** or another battle
with related versions. Each setup keeps its own link. Use **Details** to
switch setups while keeping the same seed.

[Fly over Lanzerath](http://127.0.0.1:8765/?scene=lanzerath-farms&seed=1).
The opening follows the German advance past the village in snow. Zoom
in to follow a soldier in third person, then pull back to see the ridge.
The [terrain notes](docs/lanzerath-farms.md) explain which features come
from elevation data and which are estimates.

The [battle catalogue](docs/battle-catalogue.md) includes 148 new playable
actions. **First pass** means the historical setting has a source and the
local action uses estimates. Check the scope in the browser before drawing
conclusions. Try [Gettysburg](http://127.0.0.1:8765/?scene=gettysburg-angle&seed=1)
or browse [Normandy](http://127.0.0.1:8765/?campaign=Normandy).

The archived
[simulation review](docs/research/review/README.md) covers the 120 scenarios
in the 19 packs available for that review, including unfinished cases and
the separate support exercises. The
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
At 16:00, trace a bag from the tray to the receipt and the report.
Use **Save shift** and try the day again. At closing, **Open shift** checks
the file locally and shows which signatures changed. The [shift notes](docs/research/day/README.md) cover the controls,
the paired runs and what the movement model gets wrong about carrying a load.

## Try the training grounds

Run `python3 -m http.server --bind 127.0.0.1 --directory render 8000` and open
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

Run `python3 -m http.server --bind 127.0.0.1 --directory render 8000` and open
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
python3 -m http.server --bind 127.0.0.1 --directory render 8000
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
cargo build --locked --release --bin rb
mkdir -p out
target/release/rb replay --scenario hedgerow --seed 1 --limit 120 --out "$PWD/out/hedgerow.json"
python3 -m http.server --bind 127.0.0.1 --directory render 8000
```

On a shared checkout, use the queue to build and run the CLI.

```sh
tools/rbq run -- run --scenario hedgerow --seed 1 --limit 120 --log
tools/rbq run -- replay --scenario hedgerow --seed 1 --limit 120 --out "$PWD/out/hedgerow.json"
python3 -m http.server --bind 127.0.0.1 --directory render 8000
```

Open [the local viewer](http://127.0.0.1:8000/) and drop `out/hedgerow.json` onto it. Press
`G` to browse the gallery. The
[gallery guide](render/gallery/README.md) covers generation and replay links.
The [live viewer guide](render/LIVE.md) covers running three experimental sectors
directly in a browser with WebAssembly and optional restart checkpoints.

For a close look at a single person's movements, `--motion-of` records changes of
position, destination, posture, activity and stated reason at tick resolution.
`--travel-from`
measures distance directly in the simulation. See the [paired example](docs/research/judgment/positions/README.md#repeat-the-paired-runs).

```sh
target/release/rb chronology --scenario la-fiere --seed 12 --limit 1800 \
  --motion-of 62 --travel-from 300 --leader-every 60 > out/la-fiere.12.json
```

A [prisoner record](render/SCHEMA.md#prisoners) in the chronology identifies
the person, the time and, for a captured casualty, the captor. The count in
the run report combines people who surrendered with casualties taken prisoner.
A prisoner can also be counted among the wounded.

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

On a standalone checkout with Git history, `tools/check` runs the native,
pack, tool and replay tests. Use Python 3.11+, Node 20.19+ or 22.12+ and
the pinned rustup toolchain. See [test options](docs/08-dev-loop.md#4-tests).

```sh
tools/check --quick          # no Rust build
tools/check --quick --browser  # also exercise the UI in Chrome or Chromium
rustup target add wasm32-unknown-unknown
tools/check --all            # includes WebAssembly, benchmarks and historical review packets
```

For the shared build queue and scenario-specific checks, use these commands.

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
